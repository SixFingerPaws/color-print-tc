//! Implements the struct `ColorCode`, a `&str` wrapper which can be converted to a
//! `proc_macro2::TokenStream` representing a `color_print` lazy constant.

use std::ops::Deref;

use proc_macro2::{TokenStream as TokenStream2};
use proc_macro2::{
    Span,
    Ident,
};
use quote::quote;

#[derive(Debug)]
pub struct ColorCode<'a>(&'a str);

impl<'a> ColorCode<'a> {
    /// Transforms a single color code like `"red"`, `"bold"` to a constant name.
    pub fn to_constant_name(&self) -> String {
        match self.0 {
            "/" | "-" => "CLEAR",
            "s" => "BOLD",
            "u" => "UNDERLINE",
            "i" => "ITALICS",
            "/u" => "NO_UNDERLINE",
            "/i" => "NO_ITALICS",

            "k" => "BLACK",
            "r" => "RED",
            "g" => "GREEN",
            "y" => "YELLOW",
            "b" => "BLUE",
            "m" => "MAGENTA",
            "c" => "CYAN",
            "w" => "WHITE",

            "k*" => "BRIGHT_BLACK",
            "r*" => "BRIGHT_RED",
            "g*" => "BRIGHT_GREEN",
            "y*" => "BRIGHT_YELLOW",
            "b*" => "BRIGHT_BLUE",
            "m*" => "BRIGHT_MAGENTA",
            "c*" => "BRIGHT_CYAN",
            "w*" => "BRIGHT_WHITE",

            "K" => "BG_BLACK",
            "R" => "BG_RED",
            "G" => "BG_GREEN",
            "Y" => "BG_YELLOW",
            "B" => "BG_BLUE",
            "M" => "BG_MAGENTA",
            "C" => "BG_CYAN",
            "W" => "BG_WHITE",

            "K*" => "BG_BRIGHT_BLACK",
            "R*" => "BG_BRIGHT_RED",
            "G*" => "BG_BRIGHT_GREEN",
            "Y*" => "BG_BRIGHT_YELLOW",
            "B*" => "BG_BRIGHT_BLUE",
            "M*" => "BG_BRIGHT_MAGENTA",
            "C*" => "BG_BRIGHT_CYAN",
            "W*" => "BG_BRIGHT_WHITE",

            _ => {
                return self.0.chars()
                    .map(|c| match c {
                        'a'..='z' => c.to_ascii_uppercase(),
                        '-' => '_',
                        _ => c,
                    })
                    .collect()
            }
        }.to_string()
    }
}

impl<'a> Deref for ColorCode<'a> {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<'a> From<&'a str> for ColorCode<'a> {
    fn from(code: &'a str) -> ColorCode {
        Self(code.trim())
    }
}

/// Transforms a "color/style code" like `"red"` or `"bold"` into a token stream, being a Rust path
/// to the wanted lazy constant. The given lazy constant will give the right string sequence,
/// considering `terminfo`, to set the given color/style.
impl<'a> From<ColorCode<'a>> for TokenStream2 {
    fn from(color_code: ColorCode) -> TokenStream2 {
        let constant_name = color_code.to_constant_name();
        let constant_ident = Ident::new(&constant_name, Span::call_site());
        let quoted = quote! { *color_print::#constant_ident };
        quoted.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_code_to_constant_name() {
        assert_eq!(ColorCode("abc").to_constant_name(), "ABC");
        assert_eq!(ColorCode("abc-def").to_constant_name(), "ABC_DEF");
        assert_eq!(ColorCode("abc_def").to_constant_name(), "ABC_DEF");
    }
}
