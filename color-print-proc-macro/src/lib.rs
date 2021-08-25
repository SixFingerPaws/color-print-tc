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

#[cfg(not(feature = "terminfo"))]
use ansi::ansi_get_format_args;

#[cfg(feature = "terminfo")]
use terminfo::terminfo_get_format_args;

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
