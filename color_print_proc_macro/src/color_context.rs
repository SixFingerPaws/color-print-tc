use std::convert::TryFrom;

#[derive(Debug, PartialEq, Default)]
pub struct Context<'a> ( Vec<ColorTag<'a>> );

impl<'a> Context<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn terminfo_apply_tag(&mut self, tag: ColorTag<'a>) -> Result<Vec<String>, ApplyTagError> {
        let old_state = self.state();

        if tag.is_close {
            let last_tag = self.0.last().ok_or(ApplyTagError::NoTagToClose)?;
            if !tag.change_set.is_void() && last_tag.change_set != tag.change_set {
                return Err(ApplyTagError::MismatchCloseTag);
            }
            self.0.pop().unwrap();
        } else {
            self.0.push(tag);
        }

        let new_state = self.state();
        let state_diff = StateDiff::from_diff(&old_state, &new_state);
        Ok(state_diff.terminfo_token_streams())
    }

    pub fn state(&self) -> State {
        let mut state = State::default();
        for tag in &self.0 {
            if let Some(color) = tag.change_set.foreground {
                state.foreground = ExtColor::Color(color);
            }
            if let Some(color) = tag.change_set.background {
                state.background = ExtColor::Color(color);
            }
            state.bold = state.bold | tag.change_set.bold;
            state.underline = state.underline | tag.change_set.underline;
            state.italics = state.italics | tag.change_set.italics;
            state.blink = state.blink | tag.change_set.blink;
        }
        state
    }
}

#[derive(Debug, PartialEq)]
pub enum ApplyTagError {
    NoTagToClose,
    MismatchCloseTag,
}

impl ApplyTagError {
    pub fn to_str(&self) -> &'static str {
        match self {
            Self::NoTagToClose => "No tag to close",
            Self::MismatchCloseTag => "Mismatch close tag",
        }
    }
}

#[derive(Debug, PartialEq, Default)]
pub struct State {
    foreground: ExtColor,
    background: ExtColor,
    bold: bool,
    underline: bool,
    italics: bool,
    blink: bool,
}

#[derive(Debug)]
pub struct StateDiff {
    foreground: Action<ExtColor>,
    background: Action<ExtColor>,
    bold: Action<bool>,
    underline: Action<bool>,
    italics: Action<bool>,
    blink: Action<bool>,
}

impl StateDiff {
    pub fn from_diff(old: &State, new: &State) -> Self {
        StateDiff {
            foreground: Action::from_diff(Some(old.foreground), Some(new.foreground)),
            background: Action::from_diff(Some(old.background), Some(new.background)),
            bold: Action::from_diff(Some(old.bold), Some(new.bold)),
            underline: Action::from_diff(Some(old.underline), Some(new.underline)),
            italics: Action::from_diff(Some(old.italics), Some(new.italics)),
            blink: Action::from_diff(Some(old.blink), Some(new.blink)),
        }
    }

    pub fn terminfo_token_streams(&self) -> Vec<String> {
        let mut constants = vec![];

        macro_rules! push_constant {
            ($s:expr) => {{
                constants.push($s.to_owned());
            }};
        }

        let have_to_reset = or!(
            matches!(self.foreground, Action::Change(ExtColor::Normal)),
            matches!(self.background, Action::Change(ExtColor::Normal)),
            matches!(self.bold, Action::Change(false)),
            matches!(self.blink, Action::Change(false)),
        );

        if have_to_reset {
            push_constant!("CLEAR");
            if let Some(ExtColor::Color(color)) = self.foreground.actual_value() {
                push_constant!(color.terminfo_constant(true));
            }
            if let Some(ExtColor::Color(color)) = self.background.actual_value() {
                push_constant!(color.terminfo_constant(false));
            }
            if matches!(self.bold.actual_value(), Some(true)) {
                push_constant!("BOLD");
            }
            // if self.blink == Some(true) {
            //     constants.push("BLINK");
            // }
            if matches!(self.underline.actual_value(), Some(true)) {
                push_constant!("UNDERLINE");
            }
            if matches!(self.italics.actual_value(), Some(true)) {
                push_constant!("ITALICS");
            }
        } else {
            if let Action::Change(ExtColor::Color(color)) = self.foreground {
                push_constant!(color.terminfo_constant(true));
            }
            if let Action::Change(ExtColor::Color(color)) = self.background {
                push_constant!(color.terminfo_constant(false));
            }
            if let Action::Change(true) = self.bold {
                push_constant!("BOLD");
            }
            // if self.blink == Some(true) {
            //     constants.push("BLINK");
            // }
            if let Action::Change(underline) = self.underline {
                let constant = if underline {
                    "UNDERLINE"
                } else {
                    "NO_UNDERLINE"
                };
                push_constant!(constant);
            }
            if let Action::Change(italics) = self.italics {
                let constant = if italics {
                    "ITALICS"
                } else {
                    "NO_ITALICS"
                };
                push_constant!(constant);
            }
        }

        constants
    }
}

#[derive(Debug, PartialEq)]
pub enum Action<T> {
    None,
    Keep(T),
    Change(T),
}

impl<T> Action<T> {
    pub fn actual_value(&self) -> Option<&T> {
        match self {
            Action::Keep(val) | Action::Change(val) => Some(val),
            Action::None => None,
        }
    }
}

impl<T> Action<T>
where T: PartialEq
{
    pub fn from_diff(old: Option<T>, new: Option<T>) -> Self {
        if let Some(old_val) = old {
            if let Some(new_val) = new {
                if old_val == new_val {
                    Action::Keep(old_val)
                } else {
                    Action::Change(new_val)
                }
            } else {
                Action::Keep(old_val)
            }
        } else {
            if let Some(new_val) = new {
                Action::Change(new_val)
            } else {
                Action::None
            }
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct ColorTag<'a> {
    pub source: &'a str,
    pub is_close: bool,
    pub change_set: ChangeSet,
}

#[derive(Debug, PartialEq, Default)]
pub struct ChangeSet {
    pub foreground: Option<Color>,
    pub background: Option<Color>,
    pub bold: bool,
    pub underline: bool,
    pub italics: bool,
    pub blink: bool,
}

impl ChangeSet {
    pub fn is_void(&self) -> bool {
        and!(
            self.foreground.is_none(),
            self.background.is_none(),
            !self.bold,
            !self.underline,
            !self.italics,
            !self.blink,
        )
    }
}

impl From<&[Change]> for ChangeSet {
    fn from(changes: &[Change]) -> ChangeSet {
        let mut change_set = ChangeSet::default();
        for change in changes {
            match change {
                Change::Foreground(color) => change_set.foreground = Some(*color),
                Change::Background(color) => change_set.background = Some(*color),
                Change::Bold => change_set.bold = true,
                Change::Underline => change_set.underline = true,
                Change::Italics => change_set.italics = true,
                Change::Blink => change_set.blink = true,
            }
        }
        change_set
    }
}

#[derive(Debug, PartialEq, Copy, Clone)]
pub enum Change {
    Foreground(Color),
    Background(Color),
    Bold,
    Underline,
    Italics,
    Blink,
}

impl TryFrom<&str> for Change {
    type Error = ();

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        match input {
            "s" | "strong" | "bold" => Ok(Change::Bold),
            "u" | "underline" => Ok(Change::Underline),
            "i" | "italic" | "italics" => Ok(Change::Italics),
            "blink" => Ok(Change::Blink),

            "k" | "black" => Ok(Change::Foreground(Color::new(BaseColor::Black, Intensity::Normal))),
            "r" | "red" => Ok(Change::Foreground(Color::new(BaseColor::Red, Intensity::Normal))),
            "g" | "green" => Ok(Change::Foreground(Color::new(BaseColor::Green, Intensity::Normal))),
            "y" | "yellow" => Ok(Change::Foreground(Color::new(BaseColor::Yellow, Intensity::Normal))),
            "b" | "blue" => Ok(Change::Foreground(Color::new(BaseColor::Blue, Intensity::Normal))),
            "m" | "magenta" => Ok(Change::Foreground(Color::new(BaseColor::Magenta, Intensity::Normal))),
            "c" | "cyan" => Ok(Change::Foreground(Color::new(BaseColor::Cyan, Intensity::Normal))),
            "w" | "white" => Ok(Change::Foreground(Color::new(BaseColor::White, Intensity::Normal))),

            "k!" | "black!" | "bright-black" => Ok(Change::Foreground(Color::new(BaseColor::Black, Intensity::Bright))),
            "r!" | "red!" | "bright-red" => Ok(Change::Foreground(Color::new(BaseColor::Red, Intensity::Bright))),
            "g!" | "green!" | "bright-green" => Ok(Change::Foreground(Color::new(BaseColor::Green, Intensity::Bright))),
            "y!" | "yellow!" | "bright-yellow" => Ok(Change::Foreground(Color::new(BaseColor::Yellow, Intensity::Bright))),
            "b!" | "blue!" | "bright-blue" => Ok(Change::Foreground(Color::new(BaseColor::Blue, Intensity::Bright))),
            "m!" | "magenta!" | "bright-magenta" => Ok(Change::Foreground(Color::new(BaseColor::Magenta, Intensity::Bright))),
            "c!" | "cyan!" | "bright-cyan" => Ok(Change::Foreground(Color::new(BaseColor::Cyan, Intensity::Bright))),
            "w!" | "white!" | "bright-white" => Ok(Change::Foreground(Color::new(BaseColor::White, Intensity::Bright))),

            "K" | "bg-black" => Ok(Change::Background(Color::new(BaseColor::Black, Intensity::Normal))),
            "R" | "bg-red" => Ok(Change::Background(Color::new(BaseColor::Red, Intensity::Normal))),
            "G" | "bg-green" => Ok(Change::Background(Color::new(BaseColor::Green, Intensity::Normal))),
            "Y" | "bg-yellow" => Ok(Change::Background(Color::new(BaseColor::Yellow, Intensity::Normal))),
            "B" | "bg-blue" => Ok(Change::Background(Color::new(BaseColor::Blue, Intensity::Normal))),
            "M" | "bg-magenta" => Ok(Change::Background(Color::new(BaseColor::Magenta, Intensity::Normal))),
            "C" | "bg-cyan" => Ok(Change::Background(Color::new(BaseColor::Cyan, Intensity::Normal))),
            "W" | "bg-white" => Ok(Change::Background(Color::new(BaseColor::White, Intensity::Normal))),

            "K!" | "bg-black!" | "bg-bright-black" => Ok(Change::Background(Color::new(BaseColor::Black, Intensity::Bright))),
            "R!" | "bg-red!" | "bg-bright-red" => Ok(Change::Background(Color::new(BaseColor::Red, Intensity::Bright))),
            "G!" | "bg-green!" | "bg-bright-green" => Ok(Change::Background(Color::new(BaseColor::Green, Intensity::Bright))),
            "Y!" | "bg-yellow!" | "bg-bright-yellow" => Ok(Change::Background(Color::new(BaseColor::Yellow, Intensity::Bright))),
            "B!" | "bg-blue!" | "bg-bright-blue" => Ok(Change::Background(Color::new(BaseColor::Blue, Intensity::Bright))),
            "M!" | "bg-magenta!" | "bg-bright-magenta" => Ok(Change::Background(Color::new(BaseColor::Magenta, Intensity::Bright))),
            "C!" | "bg-cyan!" | "bg-bright-cyan" => Ok(Change::Background(Color::new(BaseColor::Cyan, Intensity::Bright))),
            "W!" | "bg-white!" | "bg-bright-white" => Ok(Change::Background(Color::new(BaseColor::White, Intensity::Bright))),

            _ => Err(()),
        }
    }
}

#[derive(Debug, PartialEq, Copy, Clone)]
pub enum ExtColor{
    Normal,
    Color(Color),
}

impl Default for ExtColor {
    fn default() -> Self {
        Self::Normal
    }
}

#[derive(Debug, PartialEq, Copy, Clone)]
pub struct Color {
    base: BaseColor,
    intensity: Intensity,
}

impl Color {
    pub fn new(base: BaseColor, intensity: Intensity) -> Self {
        Self { base, intensity }
    }

    pub fn terminfo_constant(&self, is_foreground: bool) -> String {
        let mut constant = if is_foreground {
            String::new()
        } else {
            "BG_".to_string()
        };

        if matches!(self.intensity, Intensity::Bright) {
            constant.push_str("BRIGHT_");
        }

        constant.push_str(self.base.uppercase_str());

        constant
    }
}

#[derive(Debug, PartialEq, Copy, Clone)]
pub enum Intensity {
    Normal,
    Bright,
}

#[derive(Debug, PartialEq, Copy, Clone)]
pub enum BaseColor {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
}

impl BaseColor {
    pub fn uppercase_str(&self) -> &'static str {
        match self {
            Self::Black => "BLACK",
            Self::Red => "RED",
            Self::Green => "GREEN",
            Self::Yellow => "YELLOW",
            Self::Blue => "BLUE",
            Self::Magenta => "MAGENTA",
            Self::Cyan => "CYAN",
            Self::White => "WHITE",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::color_context::*;

    #[test]
    fn terminfo_apply_tag_to_context() {
        let mut context = Context::new();

        macro_rules! apply_tag {
            ($s:expr) => { context.terminfo_apply_tag(one_color_tag($s).unwrap().1).unwrap() };
        }

        let constants = apply_tag!("<r>");
        assert_eq!(constants, ["RED"]);
        let constants = apply_tag!("</r>");
        assert_eq!(constants, ["CLEAR"]);
        let constants = apply_tag!("<r>");
        assert_eq!(constants, ["RED"]);
        let constants = apply_tag!("<s>");
        assert_eq!(constants, ["BOLD"]);
        let constants = apply_tag!("</s>");
        assert_eq!(constants, ["CLEAR", "RED"]);
        let constants = apply_tag!("</r>");
        assert_eq!(constants, ["CLEAR"]);
    }

    #[test]
    fn terminfo_apply_tag_to_context_2() {
        let mut context = Context::new();

        macro_rules! apply_tag {
            ($s:expr) => { context.terminfo_apply_tag(one_color_tag($s).unwrap().1).unwrap() };
        }

        let constants = apply_tag!("<r>");
        assert_eq!(constants, ["RED"]);
        let constants = apply_tag!("<Y>");
        assert_eq!(constants, ["BG_YELLOW"]);
        let constants = apply_tag!("<s>");
        assert_eq!(constants, ["BOLD"]);
        let constants = apply_tag!("<u>");
        assert_eq!(constants, ["UNDERLINE"]);
        let constants = apply_tag!("</u>");
        assert_eq!(constants, ["NO_UNDERLINE"]);
        let constants = apply_tag!("</s>");
        assert_eq!(constants, ["CLEAR", "RED", "BG_YELLOW"]);
    }

    #[test]
    fn terminfo_apply_tag_to_context_3() {
        let mut context = Context::new();

        macro_rules! apply_tag {
            ($s:expr) => { context.terminfo_apply_tag(one_color_tag($s).unwrap().1) };
        }

        let res = apply_tag!("</r>");
        assert_eq!(res, Err(ApplyTagError::NoTagToClose));
        apply_tag!("<r>").unwrap();
        let res = apply_tag!("</s>");
        assert_eq!(res, Err(ApplyTagError::MismatchCloseTag));
    }
}
