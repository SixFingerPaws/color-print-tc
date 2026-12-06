//! Tests for user-defined RGB colors.

use std::fmt::Write as _;

#[cfg(not(feature = "terminfo"))]
mod inline {
    use super::*;
    use color_print::{cformat, cstr, cwrite, untagged};

    const BRAND: &str = "\u{1b}[38;2;255;100;0m";
    const BG_WARN: &str = "\u{1b}[48;2;255;170;0m";

    #[test]
    fn foreground_and_background() {
        assert_eq!(
            cformat!(colors = { brand: (255, 100, 0) }, "<brand>Hi</brand>"),
            format!("{BRAND}Hi\u{1b}[39m")
        );
        assert_eq!(
            cformat!(colors = { warn: "#ffaa00" }, "<bg:warn>Hi</>"),
            format!("{BG_WARN}Hi\u{1b}[49m")
        );
        assert_eq!(
            cformat!(colors = { brand: rgb(255, 100, 0) }, "<fg:brand>Hi</>"),
            format!("{BRAND}Hi\u{1b}[39m")
        );
    }

    #[test]
    fn mixed_with_builtin_tags_and_args() {
        assert_eq!(
            cformat!(
                colors = { brand: (255, 100, 0), warn: "#ffaa00", },
                "<brand,bold>{} <bg:warn>{n}</></>",
                1, n = 2
            ),
            format!("{BRAND}\u{1b}[1m1 {BG_WARN}2\u{1b}[39m\u{1b}[49m\u{1b}[22m")
        );
        assert_eq!(
            cformat!(colors = { bold_red: (255, 100, 0) }, "<bold_red>x</bold_red>"),
            format!("{BRAND}x\u{1b}[39m")
        );
        assert_eq!(
            cformat!(colors = { "my-color": (255, 100, 0) }, "<my-color>x"),
            format!("{BRAND}x\u{1b}[39m")
        );
    }

    #[test]
    fn other_macros() {
        let s: &str = cstr!(colors = { brand: (255, 100, 0) }, "<brand>x</>");
        assert_eq!(s, "\u{1b}[38;2;255;100;0mx\u{1b}[39m");

        let s: &str = untagged!(colors = { brand: (255, 100, 0) }, "<brand>x</>");
        assert_eq!(s, "x");

        let mut s = String::new();
        cwrite!(&mut s, colors = { brand: (255, 100, 0) }, "<brand>{}</>", 1).unwrap();
        assert_eq!(s, format!("{BRAND}1\u{1b}[39m"));
    }

    #[test]
    fn colors_are_per_invocation() {
        assert_eq!(cformat!(colors = { a: (1, 2, 3) }, "<a>x"), "\u{1b}[38;2;1;2;3mx\u{1b}[39m");
        assert_eq!(cformat!(colors = { a: (4, 5, 6) }, "<a>x"), "\u{1b}[38;2;4;5;6mx\u{1b}[39m");
    }
}

#[cfg(not(feature = "terminfo"))]
mod defined {
    use super::*;

    mod palette {
        color_print::define_colors! {
            brand: (255, 100, 0),
            warn: "#ffaa00",
        }
    }
    use palette::{cformat, cprintln, cstr, cwrite, cwriteln, untagged};

    #[test]
    fn define_colors() {
        assert_eq!(cformat!("<brand>{}</>", 1), "\u{1b}[38;2;255;100;0m1\u{1b}[39m");
        assert_eq!(cformat!("<red>x</>"), "\u{1b}[31mx\u{1b}[39m");
        assert_eq!(cstr!("<bg:warn>x</>"), "\u{1b}[48;2;255;170;0mx\u{1b}[49m");
        assert_eq!(untagged!("<brand>x</>"), "x");
        cprintln!("<brand>Hello</> <bg:warn>world</>");

        let mut s = String::new();
        cwrite!(&mut s, "<brand>a</>").unwrap();
        cwriteln!(&mut s, "<brand>b</>").unwrap();
        assert_eq!(
            s,
            "\u{1b}[38;2;255;100;0ma\u{1b}[39m\u{1b}[38;2;255;100;0mb\u{1b}[39m\n"
        );
    }
}

#[cfg(feature = "terminfo")]
#[test]
fn terminfo_accepts_custom_colors() {
    // RGB colors are not supported by terminfo: the tags are accepted but produce no styling.
    let mut s = String::new();
    color_print::cwrite!(&mut s, colors = { brand: (1, 2, 3) }, "<brand>x</>").unwrap();
    assert!(s.contains('x'));
}
