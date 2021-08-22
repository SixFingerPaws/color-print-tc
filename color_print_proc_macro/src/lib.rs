//! This internal library provides the following macros:
//!
//!  - `cformat!(...)`
//!  - `cprint!(...)`
//!  - `cprintln!(...)`
//!
//! Each of them have the same syntax as `format!()`, `print!()` and `println!()` respectively, but
//! they accept a additional syntax: `<FOO>` where `FOO` is a color/style name.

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

/// The same as `format!()`, but parses color tags (like `<red>`).
#[proc_macro]
pub fn cformat(input: TokenStream) -> TokenStream {
    let format_args = get_format_args(input);
    (quote! { format!(#(#format_args),*) }).into()
}

/// The same as `print!()`, but parses color tags (like `<red>`).
#[proc_macro]
pub fn cprint(input: TokenStream) -> TokenStream {
    let format_args = get_format_args(input);
    (quote! { print!(#(#format_args),*) }).into()
}

/// The same as `println!()`, but parses color tags (like `<red>`).
#[proc_macro]
pub fn cprintln(input: TokenStream) -> TokenStream {
    let format_args = get_format_args(input);
    (quote! { println!(#(#format_args),*) }).into()
}

/// TODO: named placeholders
fn get_format_args(input: TokenStream) -> Vec<TokenStream2> {
    // Parse the arguments:
    let parser = Punctuated::<Expr, Token![,]>::parse_terminated;
    let args = parser.parse(input.clone()).unwrap_or_else(|e| panic!("{}", e));

    // Retrieve the format string (first argument):
    let first_arg = args.first().expect("Format string expected");
    let format_string = if let Expr::Lit(expr_lit) = first_arg {
        if let Lit::Str(lit_str) = &expr_lit.lit {
            Some(lit_str.value())
        } else {
            None
        }
    } else {
        None
    }.expect("Format string must be a string literal");

    // Split the format string into a list of nodes; each node is either a string literal (text), a
    // placeholder for a `format!()` related macro, or a color code:
    let format_nodes = parse_format_string(&format_string)
        .unwrap_or_else(|e| panic!("{}", e));

    let mut args_iter = args.iter();
    // Skip the format string:
    args_iter.next();

    // Used only for error messages:
    let mut current_placeholder_idx = 0;

    // The final, modified format string which will be given to a `format!()` related macro:
    let mut final_format_string = String::new();

    // The return value; the first element will be replaced at the end by the final format string:
    let mut format_args = vec![TokenStream2::new()];

    // Take each parsed node and fill the two variables `final_format_string` and `format_args`
    // with the resulting data:
    for node in format_nodes {
        match node {
            Node::Text(text) => {
                // Simple string concatenation:
                final_format_string.push_str(text);
            },
            Node::Placeholder(placeholder) => {
                // Add "{...}" to the format string, and add the corresponding format argument:
                final_format_string.push_str(placeholder);
                let arg = args_iter.next()
                    .expect(&format!("Missing argument for placeholder {}", current_placeholder_idx));
                format_args.push(arg.to_token_stream());
                current_placeholder_idx += 1;
            },
            Node::Ansi(color_codes) => {
                for color_code in color_codes.split(',').map(|s| s.trim()) {
                    // Add "{}" to the format string, and add the right ANSI sequence as a format argument:
                    final_format_string.push_str("{}");
                    let token_stream = token_stream_from_color_code(color_code);
                    format_args.push(token_stream);
                }
            }
        }
    }

    // Check if there is some extraneous argument(s):
    if args_iter.next().is_some() {
        panic!("Argument is never used");
    }

    // Set the final, modified format string as the first argument:
    format_args[0] = quote! { #final_format_string }.into();

    format_args
}

/// A node inside a format string. The two variants `Text` and `Placeholder` represent the usual
/// kind of nodes that can be found in `format!()`-like macros.
///
/// E.g., the format string `"Hello, {:?}, happy day"` will have 3 nodes:
///  - `Text("Hello, ")`,
///  - `Placeholder("{:?}")`,
///  - `Text(", happy day")`.
///
/// The third kind of node: `Ansi(&str)`, represents a color code to apply.
///
/// E.g., the format string `"This is a <blue>{}<clear> idea"` will have 7 nodes:
///  - `Text("This is a ")`
///  - `Ansi("blue")`
///  - `Text("")`
///  - `Placeholder("{}")`
///  - `Text("")`
///  - `Ansi("clear")`
///  - `Text(" idea")`
///
/// Note: empty text nodes `Text("")` might be removed in a future version.
#[derive(Debug)]
enum Node<'a> {
    Text(&'a str),
    Placeholder(&'a str),
    Ansi(&'a str),
}

/// Parses a format string which may contain usual format placeholders (`{...}`) as well as color
/// codes like `"<red>"`, `"<blue,bold>"`.
fn parse_format_string(input: &str) -> Result<Vec<Node>, String> {
    /// Representation of the parsing context. Each variant's argument is the start offset of the
    /// given parse context.
    enum Context {
        /// The char actually parsed is a textual character:
        Text(usize),
        /// The char actually parsed is part of a `format!()`-like placeholder:
        Placeholder(usize),
        /// The char actually parsed is part of a color tag, like `<red>`:
        Color(usize),
    }

    let mut context = Context::Text(0);
    let mut nodes = vec![];

    for (i, c) in input.char_indices() {
        match context {
            Context::Text(text_start) => {
                let push_text = if c == '{' {
                    // Handle the start of a placeholder:
                    context = Context::Placeholder(i);
                    true
                } else if c == '<' {
                    // Handle the start of a color code:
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
                    // Handle the end of a placeholder:
                    nodes.push(Node::Placeholder(&input[ph_start..i+1]));
                    context = Context::Text(i + 1);
                }
            },
            Context::Color(color_start) => {
                if c == '>' {
                    // Handle the end of a color code:
                    nodes.push(Node::Ansi(&input[color_start+1..i]));
                    context = Context::Text(i + 1);
                }
            },
        }
    }

    // Process the end of the string:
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

/// Transforms a single color code like `"red"`, `"bold"` to a constant name.
fn color_code_to_constant_name(color_code: &str) -> String {
    color_code.chars()
        .map(|c| match c {
            'a'..='z' => c.to_ascii_uppercase(),
            '-' => '_',
            _ => c,
        })
        .collect()
}

/// Transforms a "color/style code" like `"red"` or `"bold"` into a token stream, being a Rust path
/// to the wanted lazy constant. The given lazy constant will give the right string sequence,
/// considering `terminfo`, to set the given color/style.
fn token_stream_from_color_code(color_code: &str) -> TokenStream2 {
    let constant_name = color_code_to_constant_name(color_code);
    let constant_ident = Ident::new(&constant_name, Span::call_site());
    let quoted = quote! { *color_print::all_ansi_constants::#constant_ident };
    quoted.into()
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
