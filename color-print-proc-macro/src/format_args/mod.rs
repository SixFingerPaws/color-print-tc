//! Parses the `format!`-like arguments and the format string.

mod format_arg;

use proc_macro::TokenStream;
use syn::{
    self,
    punctuated::Punctuated,
    Expr,
    Token,
    Lit,
    token::Comma,
    parse::Parser,
};

use format_arg::FormatArg;
use crate::color_context::{
    ColorTag,
};
use crate::parse::color_context::one_color_tag;

/// Retrieve the parsed arguments and the format string:
pub fn get_args_and_format_string(input: TokenStream) -> (Punctuated<FormatArg, Comma>, String)
{
    // Parse the arguments:
    let parser = Punctuated::<FormatArg, Token![,]>::parse_terminated;
    let args = parser.parse(input.clone())
        .unwrap_or_else(|e| panic!("{}", e));

    // Retrieve the format string:
    let format_string = match args.first() {
        Some(first_arg) => {
            let first_arg = &first_arg.expr;
            if let Expr::Lit(expr_lit) = first_arg {
                if let Lit::Str(lit_str) = &expr_lit.lit {
                    Some(lit_str.value())
                } else {
                    None
                }
            } else {
                None
            }.expect("Format string must be a string literal")
        },
        None => String::new(),
    };

    (args, format_string)
}

/// A node inside a format string. The two variants `Text` and `Placeholder` represent the usual
/// kind of nodes that can be found in `format!`-like macros.
///
/// E.g., the format string `"Hello, {:?}, happy day"` will have 3 nodes:
///  - `Text("Hello, ")`,
///  - `Placeholder("{:?}")`,
///  - `Text(", happy day")`.
///
/// The third kind of node: `Color(&str)`, represents a color code to apply.
///
/// E.g., the format string `"This is a <blue>{}<clear> idea"` will have 7 nodes:
///  - `Text("This is a ")`
///  - `Color("blue")`
///  - `Text("")`
///  - `Placeholder("{}")`
///  - `Text("")`
///  - `Color("clear")`
///  - `Text(" idea")`
///
/// Note: empty text nodes `Text("")` might be removed in a future version.
#[derive(Debug)]
pub enum Node<'a> {
    Text(&'a str),
    Placeholder(&'a str),
    ColorTagGroup(Vec<ColorTag<'a>>),
}

/// Parses a format string which may contain usual format placeholders (`{...}`) as well as color
/// codes like `"<red>"`, `"<blue,bold>"`.
pub fn parse_format_string(input: &str) -> Result<Vec<Node>, String> {
    /// Representation of the parsing context. Each variant's argument is the start offset of the
    /// given parse context.
    enum Context {
        /// The char actually parsed is a textual character:
        Text(usize),
        /// The char actually parsed is part of a `format!`-like placeholder:
        Placeholder(usize),
        /// The char actually parsed is part of a color tag, like `<red>`:
        Color(usize),
    }

    let mut context = Context::Text(0);
    let mut nodes = vec![];
    let mut close_angle_bracket_idx: Option<usize> = None;
    let mut nb_open_tags: isize = 0;

    for (i, c) in input.char_indices() {
        match context {
            Context::Text(text_start) => {
                let mut push_text = false;
                if c == '{' {
                    // Handle the start of a placeholder:
                    context = Context::Placeholder(i);
                    push_text = true;
                } else if c == '<' {
                    // Handle the start of a color code:
                    context = Context::Color(i);
                    push_text = true;
                } else if c == '>' {
                    if let Some(idx) = close_angle_bracket_idx {
                        if i == idx + 1 {
                            context = Context::Text(i + 1);
                            push_text = true;
                        }
                        close_angle_bracket_idx = None;
                    } else {
                        close_angle_bracket_idx = Some(i);
                    }
                };
                if push_text && text_start != i {
                    nodes.push(Node::Text(&input[text_start..i]));
                }
            },
            Context::Placeholder(ph_start) => {
                if c == '{' && i == ph_start + 1 {
                    context = Context::Text(ph_start);
                } else if c == '}' {
                    // Handle the end of a placeholder:
                    nodes.push(Node::Placeholder(&input[ph_start..i+1]));
                    context = Context::Text(i + 1);
                }
            },
            Context::Color(tag_start) => {
                if c == '<' && i == tag_start + 1 {
                    context = Context::Text(tag_start + 1);
                } else if c == '>' {
                    // Handle the end of a color code:
                    let tag_input = &input[tag_start..i+1];
                    let tag = one_color_tag(tag_input)
                        .map_err(|_| format!("Unknown tag '{}'", &tag_input))?.1;
                    nb_open_tags += if tag.is_close {
                        -1
                    } else {
                        1
                    };
                    if let Some(Node::ColorTagGroup(last_tag_group)) = nodes.last_mut() {
                        last_tag_group.push(tag);
                    } else {
                        nodes.push(Node::ColorTagGroup(vec![tag]));
                    }
                    context = Context::Text(i + 1);
                }
            },
        }
    }

    // Process the end of the string:
    match context {
        Context::Text(text_start) => {
            nodes.push(Node::Text(&input[text_start..]));

            // Auto-close remaining open tags:
            if nb_open_tags > 0 {
                let tags = (0..nb_open_tags)
                    .map(|_| ColorTag::new_close())
                    .collect::<Vec<_>>();
                nodes.push(Node::ColorTagGroup(tags));
            }

            Ok(nodes)
        },
        Context::Placeholder(_) => {
            Err("Format string: unclosed placeholder".to_owned())
        }
        Context::Color(_) => {
            Err("Format string: unclosed color tag".to_owned())
        }
    }
}
