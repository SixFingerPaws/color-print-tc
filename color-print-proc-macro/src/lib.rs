//! This internal library provides the procedural macros needed by the crate `color-print`.

extern crate proc_macro;

use proc_macro::TokenStream;
use quote::quote;

#[macro_use] mod util;
mod ansi_constants;
mod color_context;
mod parse;
mod format_string;
mod format_arg;
#[cfg(not(feature = "terminfo"))]
mod ansi;
#[cfg(feature = "terminfo")]
mod terminfo;

/// The same as `format!()`, but parses color tags.
#[proc_macro]
pub fn cformat(input: TokenStream) -> TokenStream {
    #[cfg(not(feature = "terminfo"))]
    let format_args = ansi::get_format_args(input);
    #[cfg(feature = "terminfo")]
    let format_args = terminfo::get_format_args(input);

    (quote! { format!(#(#format_args),*) }).into()
}

/// The same as `print!()`, but parses color tags.
#[proc_macro]
pub fn cprint(input: TokenStream) -> TokenStream {
    #[cfg(not(feature = "terminfo"))]
    let format_args = ansi::get_format_args(input);
    #[cfg(feature = "terminfo")]
    let format_args = terminfo::get_format_args(input);

    (quote! { print!(#(#format_args),*) }).into()
}

/// The same as `println!()`, but parses color tags.
#[proc_macro]
pub fn cprintln(input: TokenStream) -> TokenStream {
    #[cfg(not(feature = "terminfo"))]
    let format_args = ansi::get_format_args(input);
    #[cfg(feature = "terminfo")]
    let format_args = terminfo::get_format_args(input);

    (quote! { println!(#(#format_args),*) }).into()
}
