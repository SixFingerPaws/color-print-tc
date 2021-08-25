use proc_macro::TokenStream;
use proc_macro2::{
    TokenStream as TokenStream2,
};
use quote::{
    quote,
    ToTokens,
};
use syn::{
    self,
    punctuated::Punctuated,
    Expr,
    Token,
    Lit,
    parse::Parser,
};

use crate::format_arg::FormatArg;
use crate::format_string::{
    parse_format_string,
    Node,
};
use crate::color_context::Context;

/// Common code shared between the three public macros, ANSI implementation.
pub fn get_format_args(input: TokenStream) -> Vec<TokenStream2> {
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
