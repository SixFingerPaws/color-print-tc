#[cfg(feature = "terminfo")]
use {
    proc_macro2::TokenStream as TokenStream2,
    proc_macro2::{
        Ident,
        Span,
    },
    quote::quote,
};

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

/// Creates a new [`Ident`] which can be tokenized.
#[cfg(feature = "terminfo")]
pub fn ident(s: &str) -> Ident {
    Ident::new(s, Span::call_site())
}

/// Creates a new terminfo constant (available in the `color-print` package) as a token stream.
#[cfg(feature = "terminfo")]
pub fn constant_to_token_stream(constant: &str) -> TokenStream2 {
    let constant_ident = ident(constant);
    (quote! { *color_print::#constant_ident }).into()
}
