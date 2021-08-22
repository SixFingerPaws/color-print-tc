extern crate proc_macro;

use proc_macro::{
    TokenStream,
};
use proc_macro2::{
    TokenStream as TokenStream2,
    Span,
    Ident,
};
use quote::{
    quote,
    ToTokens,
};
use syn::{
    self,
    parse::Parser,
    punctuated::Punctuated,
    Expr,
    Token,
    Lit,
};

#[proc_macro]
pub fn cformat(input: TokenStream) -> TokenStream {
    let format_args = get_format_args(input);
    (quote! { format!(#(#format_args),*) }).into()
}

#[proc_macro]
pub fn cprint(input: TokenStream) -> TokenStream {
    let format_args = get_format_args(input);
    (quote! { print!(#(#format_args),*) }).into()
}

#[proc_macro]
pub fn cprintln(input: TokenStream) -> TokenStream {
    let format_args = get_format_args(input);
    (quote! { println!(#(#format_args),*) }).into()
}

/// TODO: named placeholders
fn get_format_args(input: TokenStream) -> Vec<TokenStream2> {
    let parser = Punctuated::<Expr, Token![,]>::parse_terminated;
    let args = parser.parse(input.clone()).unwrap();
    if args.is_empty() {
        panic!("Format string expected");
    }
    let format_string = if let Expr::Lit(expr_lit) = &args[0] {
        if let Lit::Str(lit_str) = &expr_lit.lit {
            Some(lit_str.value())
        } else {
            None
        }
    } else {
        None
    }.expect("Format string must be a string literal");

    let format_nodes = parse_format_string(&format_string)
        .unwrap_or_else(|e| panic!("{}", e));

    let mut args_iter = args.iter();
    args_iter.next();
    let mut current_placeholder_idx = 0;
    let mut format_args = vec![TokenStream2::new()];

    let mut final_format_string = String::new();
    for node in format_nodes {
        match node {
            Node::Text(text) => {
                final_format_string.push_str(text);
            },
            Node::Placeholder(placeholder) => {
                final_format_string.push_str(placeholder);
                let arg = args_iter.next()
                    .expect(&format!("Missing argument for placeholder {}", current_placeholder_idx));
                format_args.push(arg.to_token_stream());
                current_placeholder_idx += 1;
            },
            Node::Ansi(color_code) => {
                final_format_string.push_str("{}");
                let constant_name = color_code_to_constant_name(color_code);
                let constant_ident = Ident::new(&constant_name, Span::call_site());
                let token_stream = quote! {
                    *color_print::all_codes::#constant_ident
                }.into();
                format_args.push(token_stream);
            }
        }
    }

    if args_iter.next().is_some() {
        panic!("Argument is never used");
    }

    format_args[0] = quote! { #final_format_string }.into();

    format_args
}

#[derive(Debug)]
enum Node<'a> {
    Text(&'a str),
    Placeholder(&'a str),
    Ansi(&'a str),
}

fn parse_format_string(input: &str) -> Result<Vec<Node>, String> {
    enum Context {
        Text(usize),
        Placeholder(usize),
        Color(usize),
    }
    let mut context = Context::Text(0);
    let mut nodes = vec![];

    for (i, c) in input.char_indices() {
        match context {
            Context::Text(text_start) => {
                let push_text = if c == '{' {
                    context = Context::Placeholder(i);
                    true
                } else if c == '<' {
                    context = Context::Color(i);
                    true
                } else {
                    false
                };
                if push_text {
                    nodes.push(Node::Text(&input[text_start..i]));
                }
            },
            Context::Placeholder(ph_start) => {
                if c == '}' {
                    nodes.push(Node::Placeholder(&input[ph_start..i+1]));
                    context = Context::Text(i + 1);
                }
            },
            Context::Color(color_start) => {
                if c == '>' {
                    nodes.push(Node::Ansi(&input[color_start+1..i]));
                    context = Context::Text(i + 1);
                }
            },
        }
    }

    match context {
        Context::Text(text_start) => {
            nodes.push(Node::Text(&input[text_start..]));
            Ok(nodes)
        },
        Context::Placeholder(_) => {
            Err("Format string: unclosed placeholder".to_owned())
        }
        Context::Color(_) => {
            Err("Format string: unclosed color tag".to_owned())
        }
    }
}

fn color_code_to_constant_name(color_code: &str) -> String {
    color_code.chars()
        .map(|c| match c {
            'a'..='z' => c.to_ascii_uppercase(),
            '-' => '_',
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_code_to_constant_name() {
        assert_eq!(color_code_to_constant_name("abc"), "ABC");
        assert_eq!(color_code_to_constant_name("abc-def"), "ABC_DEF");
        assert_eq!(color_code_to_constant_name("abc_def"), "ABC_DEF");
    }
}
