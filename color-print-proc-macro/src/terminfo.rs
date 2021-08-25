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
    parse::Parser,
    punctuated::Punctuated,
    Expr,
    Token,
    Lit,
};

use crate::format_arg::FormatArg;
use crate::color_context::Context;
use crate::format_string::{
    parse_format_string,
    Node,
};
use crate::util::{
    constant_to_token_stream,
    ident,
};

/// Common code shared between the three public macros, terminfo implementation.
pub fn get_format_args(input: TokenStream) -> Vec<TokenStream2> {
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
                    let varname_ident = ident(&varname);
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
