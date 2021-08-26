//! This internal library provides the procedural macros needed by the crate `color-print`.

extern crate proc_macro;

use proc_macro::TokenStream;
use quote::quote;
use crate::util::ident;

#[macro_use]
mod util;
#[cfg(not(feature = "terminfo"))]
mod ansi;
mod ansi_constants;
mod color_context;
mod format_args;
mod parse;
#[cfg(feature = "terminfo")]
mod terminfo;

/// The same as `format!()`, but parses color tags.
#[proc_macro]
pub fn cformat(input: TokenStream) -> TokenStream {
    get_macro(input, "format")
}

/// The same as `print!()`, but parses color tags.
#[proc_macro]
pub fn cprint(input: TokenStream) -> TokenStream {
    get_macro(input, "print")
}

/// The same as `println!()`, but parses color tags.
#[proc_macro]
pub fn cprintln(input: TokenStream) -> TokenStream {
    get_macro(input, "println")
}

/// Transform the given token stream by formatting color tags.
fn get_macro(input: TokenStream, macro_name: &str) -> TokenStream {
    #[cfg(not(feature = "terminfo"))]
    let format_args = crate::ansi::get_format_args(input);
    #[cfg(feature = "terminfo")]
    let format_args = crate::terminfo::get_format_args(input);

    let macro_name = ident(macro_name);

    (quote! { #macro_name!(#(#format_args),*) }).into()
}
