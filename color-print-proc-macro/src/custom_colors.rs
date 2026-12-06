//! User-defined (custom) RGB colors.
//!
//! Custom colors can be given to any public macro through an optional configuration argument,
//! placed right before the format string:
//!
//! ```text
//! cprintln!(colors = { brand: (255, 100, 0), warn: "#ffaa00" }, "<brand>Hello</> <bg:warn>!</>");
//! ```
//!
//! Each color value can be written as:
//!  - a tuple `(r, g, b)`,
//!  - a function call `rgb(r, g, b)`,
//!  - a string literal `"#rrggbb"`.
//!
//! The custom colors are stored in a thread-local registry while the macro invocation is being
//! processed, so the tag parser (which is made of plain `nom` functions) can look them up.

use std::cell::RefCell;
use std::collections::HashMap;

use proc_macro2::{Delimiter, Span, TokenStream as TokenStream2, TokenTree};
use quote::{quote, ToTokens};
use syn::{
    parenthesized,
    parse::{Parse, ParseStream, Parser},
    punctuated::Punctuated,
    spanned::Spanned,
    Ident, LitInt, LitStr, Token,
};

use crate::color_context::ColorRgb;
use crate::error::{Error, SpanError};

thread_local! {
    static REGISTRY: RefCell<HashMap<String, ColorRgb>> = RefCell::new(HashMap::new());
}

/// Looks up a custom color by its name, in the colors registered for the current macro
/// invocation.
pub fn lookup(name: &str) -> Option<ColorRgb> {
    REGISTRY.with(|r| r.borrow().get(name).cloned())
}

/// Replaces the registered custom colors.
fn install(colors: HashMap<String, ColorRgb>) {
    REGISTRY.with(|r| *r.borrow_mut() = colors);
}

/// Checks if a character can be part of a custom color name.
pub fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

/// Checks if a character can start a custom color name.
pub fn is_name_start_char(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

/// A single `name: value` entry of a custom colors definition.
struct Entry {
    name: String,
    span: Span,
    color: ColorRgb,
}

impl Parse for Entry {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let (name, span) = if input.peek(LitStr) {
            let lit: LitStr = input.parse()?;
            (lit.value(), lit.span())
        } else {
            let ident: Ident = input.parse()?;
            (ident.to_string(), ident.span())
        };
        let _: Token![:] = input.parse()?;
        let color = parse_color_value(input)?;
        Ok(Entry { name, span, color })
    }
}

/// Parses an RGB color value: `(r, g, b)`, `rgb(r, g, b)` or `"#rrggbb"`.
fn parse_color_value(input: ParseStream) -> syn::Result<ColorRgb> {
    fn components(input: ParseStream) -> syn::Result<ColorRgb> {
        let content;
        parenthesized!(content in input);
        let nums = Punctuated::<LitInt, Token![,]>::parse_terminated(&content)?;
        if nums.len() != 3 {
            return Err(syn::Error::new(
                nums.span(),
                "Expected 3 RGB components between 0 and 255",
            ));
        }
        let mut c = [0u8; 3];
        for (i, n) in nums.iter().enumerate() {
            c[i] = n.base10_parse::<u8>().map_err(|_| {
                syn::Error::new(n.span(), "RGB component must be a number between 0 and 255")
            })?;
        }
        Ok(ColorRgb { r: c[0], g: c[1], b: c[2] })
    }

    if input.peek(LitStr) {
        let lit: LitStr = input.parse()?;
        return parse_hex(&lit.value())
            .ok_or_else(|| syn::Error::new(lit.span(), "Expected a color like \"#rrggbb\""));
    }
    if input.peek(Ident) {
        let ident: Ident = input.parse()?;
        if ident != "rgb" {
            return Err(syn::Error::new(
                ident.span(),
                "Expected `(r, g, b)`, `rgb(r, g, b)` or \"#rrggbb\"",
            ));
        }
    }
    components(input)
}

/// Parses an HTML-like hex color: `#rrggbb`.
fn parse_hex(s: &str) -> Option<ColorRgb> {
    let hex = s.strip_prefix('#')?;
    if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let c = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    Some(ColorRgb { r: c(0)?, g: c(2)?, b: c(4)? })
}

/// Parses and validates the body of a custom colors definition (the content of the braces in
/// `colors = { ... }`, or the input of `define_colors!`).
pub fn parse_definitions(body: TokenStream2) -> Result<HashMap<String, ColorRgb>, SpanError> {
    let entries = Punctuated::<Entry, Token![,]>::parse_terminated
        .parse2(body)
        .map_err(|e| SpanError::new(Error::Parse(e.to_string()), Some(e.span())))?;

    let mut colors = HashMap::new();
    for entry in entries {
        let span = entry.span;
        let err = |msg: String| SpanError::new(Error::CustomColor(msg), Some(span));
        let name = &entry.name;
        let mut chars = name.chars();
        let valid = chars.next().map_or(false, is_name_start_char) && chars.all(is_name_char);
        if !valid {
            return Err(err(format!(
                "Invalid custom color name \"{name}\": it must start with a letter or `_`, \
                 followed by letters, digits, `_` or `-`"
            )));
        }
        if is_builtin(name) {
            return Err(err(format!(
                "Custom color name \"{name}\" conflicts with a built-in tag"
            )));
        }
        if colors.insert(name.clone(), entry.color).is_some() {
            return Err(err(format!("Custom color \"{name}\" is defined twice")));
        }
    }
    Ok(colors)
}

/// Checks if the name is already understood by the built-in tag parser.
fn is_builtin(name: &str) -> bool {
    let saved = REGISTRY.with(|r| std::mem::take(&mut *r.borrow_mut()));
    let tag = format!("<{name}>");
    let result = matches!(crate::parse::color_tag(&tag), Ok(("", _)));
    install(saved);
    result
}

/// If the input starts with a `colors = { ... }` configuration argument, removes it (and its
/// trailing comma) from the input and registers the custom colors. Otherwise, clears the
/// registry and returns the input unchanged.
///
/// Must be called at the beginning of each macro invocation.
pub fn extract_config(input: TokenStream2) -> Result<TokenStream2, SpanError> {
    install(HashMap::new());

    let tokens: Vec<TokenTree> = input.clone().into_iter().collect();
    let body = match tokens.as_slice() {
        [TokenTree::Ident(ident), TokenTree::Punct(eq), TokenTree::Group(group), ..]
            if ident == "colors"
                && eq.as_char() == '='
                && group.delimiter() == Delimiter::Brace =>
        {
            group.stream()
        }
        _ => return Ok(input),
    };

    let mut rest = tokens[3..].iter();
    match rest.next() {
        None => {}
        Some(TokenTree::Punct(p)) if p.as_char() == ',' => {}
        Some(other) => {
            return Err(SpanError::new(
                Error::Parse("Expected `,` after the `colors = { ... }` argument".to_owned()),
                Some(other.span()),
            ));
        }
    }

    install(parse_definitions(body)?);
    Ok(rest.cloned().collect())
}

/// Implements the `define_colors!()` macro: generates local wrappers around every public macro,
/// with the given custom colors already configured.
pub fn define_colors(input: TokenStream2) -> Result<TokenStream2, SpanError> {
    // Validate the definitions now, so errors are reported at the definition site:
    parse_definitions(input.clone())?;
    install(HashMap::new());

    let colors = quote! { colors = { #input } };
    let simple_macros = [
        "cformat", "cprint", "cprintln", "ceprint", "ceprintln", "cstr", "untagged",
    ];
    let write_macros = ["cwrite", "cwriteln"];

    let mut output = TokenStream2::new();
    for name in simple_macros {
        let name = crate::util::ident(name);
        quote! {
            #[allow(unused_macros)]
            macro_rules! #name {
                ($($args:tt)*) => { ::color_print::#name!(#colors, $($args)*) };
            }
            #[allow(unused_imports)]
            pub(crate) use #name;
        }
        .to_tokens(&mut output);
    }
    for name in write_macros {
        let name = crate::util::ident(name);
        quote! {
            #[allow(unused_macros)]
            macro_rules! #name {
                ($dst:expr, $($args:tt)*) => { ::color_print::#name!($dst, #colors, $($args)*) };
            }
            #[allow(unused_imports)]
            pub(crate) use #name;
        }
        .to_tokens(&mut output);
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_values() {
        let colors = parse_definitions(quote! {
            brand: (255, 100, 0),
            warn: rgb(1, 2, 3),
            "my-color": "#0a0B0c",
        })
        .unwrap();
        assert_eq!(colors["brand"], ColorRgb { r: 255, g: 100, b: 0 });
        assert_eq!(colors["warn"], ColorRgb { r: 1, g: 2, b: 3 });
        assert_eq!(colors["my-color"], ColorRgb { r: 10, g: 11, b: 12 });
    }

    #[test]
    fn reject_bad_definitions() {
        assert!(parse_definitions(quote! { brand: (256, 0, 0) }).is_err());
        assert!(parse_definitions(quote! { brand: (1, 2) }).is_err());
        assert!(parse_definitions(quote! { brand: "#12345" }).is_err());
        assert!(parse_definitions(quote! { red: (1, 2, 3) }).is_err());
        assert!(parse_definitions(quote! { bold: (1, 2, 3) }).is_err());
        assert!(parse_definitions(quote! { "1abc": (1, 2, 3) }).is_err());
        assert!(parse_definitions(quote! { a1: (1, 2, 3), a1: (1, 2, 3) }).is_err());
    }

    #[test]
    fn extract() {
        let rest = extract_config(quote! { colors = { brand: (1, 2, 3) }, "<brand>x", 1 }).unwrap();
        assert_eq!(rest.to_string(), quote! { "<brand>x", 1 }.to_string());
        assert_eq!(lookup("brand"), Some(ColorRgb { r: 1, g: 2, b: 3 }));

        let rest = extract_config(quote! { "<red>x" }).unwrap();
        assert_eq!(rest.to_string(), quote! { "<red>x" }.to_string());
        assert_eq!(lookup("brand"), None);
    }
}
