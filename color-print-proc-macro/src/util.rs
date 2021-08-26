/// Joins the arguments with `&&` operators.
macro_rules! and {
    ($($expr:expr),* $(,)?) => {
        $($expr)&&*
    };
}

/// Joins the arguments with `||` operators.
#[cfg(feature = "terminfo")]
macro_rules! or {
    ($($expr:expr),* $(,)?) => {
        $($expr)||*
    };
}

use std::fmt::Display;

use proc_macro2::{Ident, Span, TokenStream as TokenStream2};
use syn::LitStr;

/// Creates a new [`Ident`] which can be tokenized.
pub fn ident(s: &str) -> Ident {
    Ident::new(s, Span::call_site())
}

/// Creates a new [`LitStr`] which can be tokenized.
pub fn literal_string(s: &str) -> LitStr {
    LitStr::new(s, Span::call_site())
}

pub fn new_error(span: Option<Span>, err: impl Display) -> TokenStream2 {
    let span = span.unwrap_or_else(|| Span::call_site());
    syn::Error::new(span, err).to_compile_error()
}
