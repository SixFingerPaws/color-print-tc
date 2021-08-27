use std::convert::TryInto;

use super::nom_prelude::complete::*;
use super::{Parser, Input, ParseResult};
use crate::color_context::{Change, ChangeSet, Color, Color256, ColorRgb, ColorTag};

/// Parses a color tag.
#[rustfmt::skip]
pub fn one_color_tag<'a>(input: Input<'a>) -> ParseResult<'a, ColorTag> {
    map(
        consumed(
            delimited(
                tag("<"),
                alt((
                    map(
                        preceded(
                            tag("/"),
                            separated_list0(tag(";"), one_change)
                        ),
                        |changes| (true, changes)
                    ),
                    map(
                        separated_list1(tag(";"), one_change),
                        |changes| (false, changes)
                    )
                )),
                tag(">"),
            )
        ),
        |(source, (is_close, changes))| ColorTag {
            source: Some(source),
            span: None,
            is_close,
            change_set: ChangeSet::from(changes.as_ref()),
        }
    )
    (input)
}

/// Parses a sub-part of a color tag, like `"red"` inside `"<red;bold>"`.
#[rustfmt::skip]
pub fn one_change<'a>(input: Input<'a>) -> ParseResult<'a, Change> {
    spaced(
        alt((
            one_change_string,
            one_change_color256,
            one_change_color_rgb,
        ))
    )
    (input)
}

/// Parses a sub-part of a color tag, like `"red"` inside `"<red;bold>"`.
#[rustfmt::skip]
pub fn one_change_string<'a>(input: Input<'a>) -> ParseResult<'a, Change> {
    map_res(
        recognize(
            many1(none_of(";> "))
        ),
        |s: Input<'a>| s.try_into()
    )
    (input)
}

/// Parses a 256-color color.
#[rustfmt::skip]
pub fn one_change_color256<'a>(input: Input<'a>) -> ParseResult<'a, Change> {
    alt((
        map(
            preceded(opt(tag("fg-")), u8),
            |n| Change::Foreground(Color::Color256(Color256(n)))
        ),
        map(
            preceded(tag("bg-"), u8),
            |n| Change::Background(Color::Color256(Color256(n)))
        ),
    ))
    (input)
}

/// Parses an RGB color.
#[rustfmt::skip]
pub fn one_change_color_rgb<'a>(input: Input<'a>) -> ParseResult<'a, Change> {
    map(
        pair(
            alt((
                map(tag("rgb"), |_| true),
                map(tag("RGB"), |_| false),
            )),
            delimited(
                spaced(tag("(")),
                tuple((
                    u8,
                    spaced(tag(",")),
                    u8,
                    spaced(tag(",")),
                    u8,
                )),
                spaced(tag(")")),
            ),
        ),
        |(fg, (r, _, g, _, b))| if fg {
            Change::Foreground(Color::Rgb(ColorRgb { r, g, b }))
        } else {
            Change::Background(Color::Rgb(ColorRgb { r, g, b }))
        }
    )
    (input)
}

fn spaced<'a, P, V>(parser: P) -> impl Parser<'a, V>
where
    P: Parser<'a, V>,
{
    delimited(
        multispace0,
        parser,
        multispace0,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color_context::{Color, Color16, BaseColor, Intensity};

    macro_rules! tag {
        ($source:expr, $is_close:expr, $($changes:expr),*) => {
            ColorTag {
                source: Some($source),
                span: None,
                is_close: $is_close,
                change_set: ChangeSet::from(&[$($changes),*][..]),
            }
        };
    }
    macro_rules! open_tag {
        ($source:expr, [ $($changes:expr),* $(,)? ]) => { tag!($source, false, $($changes),*) };
    }
    macro_rules! close_tag {
        ($source:expr, [ $($changes:expr),* $(,)? ]) => { tag!($source, true, $($changes),*) };
    }
    macro_rules! color16 {
        ($base_color:ident, $intensity:ident) => {
            Color::Color16(Color16::new(BaseColor::$base_color, Intensity::$intensity))
        }
    }

    #[test]
    fn parse_change() {
        let change = one_change("b").unwrap().1;
        assert_eq!(change, Change::Foreground(color16!(Blue, Normal)));
        let change = one_change("s").unwrap().1;
        assert_eq!(change, Change::Bold);
    }

    #[test]
    fn parse_tag() {
        let tag = one_color_tag("<s>").unwrap().1;
        assert_eq!(tag, open_tag!("<s>", [Change::Bold]));

        let tag = one_color_tag("<s;y!>...").unwrap().1;
        assert_eq!(
            tag,
            open_tag!(
                "<s;y!>",
                [
                    Change::Bold,
                    Change::Foreground(color16!(Yellow, Bright)),
                ]
            )
        );

        let tag = one_color_tag("</u;y;k;B>...").unwrap().1;
        assert_eq!(
            tag,
            close_tag!(
                "</u;y;k;B>",
                [
                    Change::Underline,
                    Change::Foreground(color16!(Black, Normal)),
                    Change::Background(color16!(Blue, Normal)),
                ]
            )
        );
    }

    #[test]
    fn parse_color256() {
        let tag = one_color_tag("<48>").unwrap().1;
        assert_eq!(tag, open_tag!("<48>", [Change::Foreground(Color::Color256(Color256(48)))]));
        let tag = one_color_tag("<fg-48>").unwrap().1;
        assert_eq!(tag, open_tag!("<fg-48>", [Change::Foreground(Color::Color256(Color256(48)))]));
        let tag = one_color_tag("<bg-48>").unwrap().1;
        assert_eq!(tag, open_tag!("<bg-48>", [Change::Background(Color::Color256(Color256(48)))]));
    }

    #[test]
    fn parse_color_rgb() {
        let tag = one_color_tag("<rgb(1,2,3)>").unwrap().1;
        assert_eq!(tag, open_tag!("<rgb(1,2,3)>", [
            Change::Foreground(Color::Rgb(ColorRgb{ r: 1, g: 2, b: 3}))
        ]));

        let tag = one_color_tag("<RGB(1,2,3)>").unwrap().1;
        assert_eq!(tag, open_tag!("<RGB(1,2,3)>", [
            Change::Background(Color::Rgb(ColorRgb{ r: 1, g: 2, b: 3}))
        ]));

        let tag = one_color_tag("<rgb( 1 , 2 , 3  )>").unwrap().1;
        assert_eq!(tag, open_tag!("<rgb( 1 , 2 , 3  )>", [
            Change::Foreground(Color::Rgb(ColorRgb{ r: 1, g: 2, b: 3}))
        ]));
    }

    #[test]
    fn spaces_in_tag() {
        let tag = one_color_tag("<s  >").unwrap().1;
        assert_eq!(tag, open_tag!("<s  >", [Change::Bold]));

        let tag = one_color_tag("<  s>").unwrap().1;
        assert_eq!(tag, open_tag!("<  s>", [Change::Bold]));

        let tag = one_color_tag("<  s   > ...").unwrap().1;
        assert_eq!(tag, open_tag!("<  s   >", [Change::Bold]));

        let tag = one_color_tag("<  s  ;   \t y!>...").unwrap().1;
        assert_eq!(
            tag,
            open_tag!(
                "<  s  ;   \t y!>",
                [
                    Change::Bold,
                    Change::Foreground(color16!(Yellow, Bright)),
                ]
            )
        );
    }

    #[test]
    fn empty_tag_is_err() {
        assert!(one_color_tag("<>").is_err());
        assert!(one_color_tag("<  >").is_err());
    }
}
