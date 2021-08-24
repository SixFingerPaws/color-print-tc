//! This internal library provides the following macros:
//!
//!  - `cformat!(...)`
//!  - `cprint!(...)`
//!  - `cprintln!(...)`
//!
//! Each of them have the same syntax as `format!()`, `print!()` and `println!()` respectively, but
//! they accept a additional syntax: `<FOO>` where `FOO` is a color/style name.

extern crate proc_macro;

use proc_macro::TokenStream;
use proc_macro2::{
    TokenStream as TokenStream2,
};
#[cfg(feature = "terminfo")]
use proc_macro2::{
    Ident,
    Span,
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

#[macro_use] mod util;
mod ansi;
mod color_context;
mod parse;
mod format_arg;

use format_arg::FormatArg;
use color_context::{
    Context,
    ColorTag,
};
use parse::color_context::one_color_tag;

/// The same as `format!()`, but parses color tags (like `<red>`).
#[cfg(feature = "terminfo")]
#[proc_macro]
pub fn terminfo_cformat(input: TokenStream) -> TokenStream {
    let format_args = terminfo_get_format_args(input);
    (quote! { format!(#(#format_args),*) }).into()
}

/// The same as `print!()`, but parses color tags (like `<red>`).
#[cfg(feature = "terminfo")]
#[proc_macro]
pub fn terminfo_cprint(input: TokenStream) -> TokenStream {
    let format_args = terminfo_get_format_args(input);
    (quote! { print!(#(#format_args),*) }).into()
}

/// The same as `println!()`, but parses color tags (like `<red>`).
#[cfg(feature = "terminfo")]
#[proc_macro]
pub fn terminfo_cprintln(input: TokenStream) -> TokenStream {
    let format_args = terminfo_get_format_args(input);
    (quote! { println!(#(#format_args),*) }).into()
}

/// The same as `format!()`, but parses color tags (like `<red>`).
#[cfg(not(feature = "terminfo"))]
#[proc_macro]
pub fn ansi_cformat(input: TokenStream) -> TokenStream {
    let format_args = ansi_get_format_args(input);
    (quote! { format!(#(#format_args),*) }).into()
}

/// The same as `print!()`, but parses color tags (like `<red>`).
#[cfg(not(feature = "terminfo"))]
#[proc_macro]
pub fn ansi_cprint(input: TokenStream) -> TokenStream {
    let format_args = ansi_get_format_args(input);
    (quote! { print!(#(#format_args),*) }).into()
}

/// The same as `println!()`, but parses color tags (like `<red>`).
#[cfg(not(feature = "terminfo"))]
#[proc_macro]
pub fn ansi_cprintln(input: TokenStream) -> TokenStream {
    let format_args = ansi_get_format_args(input);
    (quote! { println!(#(#format_args),*) }).into()
}

#[cfg(feature = "terminfo")]
fn constant_to_token_stream(constant: &str) -> TokenStream2 {
    let constant_ident = Ident::new(constant, Span::call_site());
    (quote! { *color_print::#constant_ident }).into()
}

#[cfg(feature = "terminfo")]
fn terminfo_get_format_args(input: TokenStream) -> Vec<TokenStream2> {
    // Parse the arguments:
    let parser = Punctuated::<FormatArg, Token![,]>::parse_terminated;
    let args = parser.parse(input.clone()).unwrap_or_else(|e| panic!("{}", e));

    // Retrieve the format string (first argument):
    let first_arg = &args.first().expect("Format string expected").expr;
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

    let mut current_color_idx = 0;
    let mut color_format_args: Vec<TokenStream2> = vec![];
    let mut color_context = Context::new();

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
            Node::ColorTag(tag) => {
                let constants = color_context.terminfo_apply_tag(tag)
                    .unwrap_or_else(|e| panic!("{}", e))
                    .iter()
                    .map(|s| constant_to_token_stream(s))
                    .collect::<Vec<_>>();
                for constant in constants {
                    // Add "{}" to the format string, and add the right ANSI sequence as a format argument:
                    let varname = format!("__color_print__color_{}", current_color_idx);
                    final_format_string.push_str(&format!("{{{}}}", varname));
                    current_color_idx += 1;
                    let varname_ident = Ident::new(&varname, Span::call_site());
                    let token_stream = quote! {
                        #varname_ident = #constant
                    }.into();
                    color_format_args.push(token_stream);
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
    // Add the color named arguments:
    format_args.extend(color_format_args.into_iter());

    format_args
}

#[cfg(not(feature = "terminfo"))]
fn ansi_get_format_args(input: TokenStream) -> Vec<TokenStream2> {
    // Parse the arguments:
    let parser = Punctuated::<FormatArg, Token![,]>::parse_terminated;
    let args = parser.parse(input.clone())
        .unwrap_or_else(|e| panic!("{}", e));

    // Retrieve the format string (first argument):
    let first_arg = &args.first().expect("Format string expected").expr;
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

    // The final, modified format string which will be given to a `format!()` related macro:
    let mut final_format_string = String::new();

    let mut color_context = Context::new();

    for node in format_nodes {
        match node {
            Node::Text(s) | Node::Placeholder(s) => {
                // Simple string concatenation:
                final_format_string.push_str(s);
            },
            Node::ColorTag(tag) => {
                let ansi_string = color_context.ansi_apply_tag(tag)
                    .unwrap_or_else(|e| panic!("{}", e));
                final_format_string.push_str(&ansi_string);
            }
        }
    }

    let mut args = args.iter()
        .map(|arg| arg.to_token_stream());
    args.next();

    let final_format_string = quote! { #final_format_string }.into();
    let final_args = std::iter::once(final_format_string).chain(args);

    final_args
        .collect::<Vec<_>>()
}

/// A node inside a format string. The two variants `Text` and `Placeholder` represent the usual
/// kind of nodes that can be found in `format!()`-like macros.
///
/// E.g., the format string `"Hello, {:?}, happy day"` will have 3 nodes:
///  - `Text("Hello, ")`,
///  - `Placeholder("{:?}")`,
///  - `Text(", happy day")`.
///
/// The third kind of node: `Color(&str)`, represents a color code to apply.
///
/// E.g., the format string `"This is a <blue>{}<clear> idea"` will have 7 nodes:
///  - `Text("This is a ")`
///  - `Color("blue")`
///  - `Text("")`
///  - `Placeholder("{}")`
///  - `Text("")`
///  - `Color("clear")`
///  - `Text(" idea")`
///
/// Note: empty text nodes `Text("")` might be removed in a future version.
#[derive(Debug)]
enum Node<'a> {
    Text(&'a str),
    Placeholder(&'a str),
    ColorTag(ColorTag<'a>),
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
    let mut close_angle_bracket_idx: Option<usize> = None;

    for (i, c) in input.char_indices() {
        match context {
            Context::Text(text_start) => {
                let mut push_text = false;
                if c == '{' {
                    // Handle the start of a placeholder:
                    context = Context::Placeholder(i);
                    push_text = true;
                } else if c == '<' {
                    // Handle the start of a color code:
                    context = Context::Color(i);
                    push_text = true;
                } else if c == '>' {
                    if let Some(idx) = close_angle_bracket_idx {
                        if i == idx + 1 {
                            context = Context::Text(i + 1);
                            push_text = true;
                        }
                        close_angle_bracket_idx = None;
                    } else {
                        close_angle_bracket_idx = Some(i);
                    }
                };
                if push_text {
                    nodes.push(Node::Text(&input[text_start..i]));
                }
            },
            Context::Placeholder(ph_start) => {
                if c == '{' && i == ph_start + 1 {
                    context = Context::Text(ph_start);
                } else if c == '}' {
                    // Handle the end of a placeholder:
                    nodes.push(Node::Placeholder(&input[ph_start..i+1]));
                    context = Context::Text(i + 1);
                }
            },
            Context::Color(tag_start) => {
                if c == '<' && i == tag_start + 1 {
                    context = Context::Text(tag_start + 1);
                } else if c == '>' {
                    // Handle the end of a color code:
                    let tag_input = &input[tag_start..i+1];
                    let tag = one_color_tag(tag_input)
                        .map_err(|_| format!("Unable to parse the tag '{}'", &tag_input))?.1;
                    nodes.push(Node::ColorTag(tag));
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
