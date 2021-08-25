use std::convert::TryFrom;
use std::fmt;

#[derive(Debug, PartialEq, Default)]
pub struct Context<'a> ( Vec<ColorTag<'a>> );

impl<'a> Context<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    #[cfg(feature = "terminfo")]
    pub fn terminfo_apply_tag(&mut self, tag: ColorTag<'a>) -> Result<Vec<String>, ApplyTagError> {
        let state_diff = self.apply_tag_and_get_diff(tag)?;
        Ok(state_diff.terminfo_token_streams())
    }

    #[cfg(not(feature = "terminfo"))]
    pub fn ansi_apply_tag(&mut self, tag: ColorTag<'a>) -> Result<String, ApplyTagError> {
        let state_diff = self.apply_tag_and_get_diff(tag)?;
        Ok(state_diff.ansi_string())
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

    fn apply_tag_and_get_diff(&mut self, tag: ColorTag<'a>) -> Result<StateDiff, ApplyTagError> {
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
        Ok(StateDiff::from_diff(&old_state, &new_state))
    }
}

#[derive(Debug, PartialEq)]
pub enum ApplyTagError {
    NoTagToClose,
    MismatchCloseTag,
}

impl fmt::Display for ApplyTagError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", match self {
            Self::NoTagToClose => "No tag to close",
            Self::MismatchCloseTag => "Mismatch close tag",
        })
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

    #[cfg(feature = "terminfo")]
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

    #[cfg(not(feature = "terminfo"))]
    pub fn ansi_string(&self) -> String {
        use crate::ansi_constants::*;

        let mut output = String::new();

        macro_rules! push_code {
            ($($codes:expr),*) => { output.push_str(&generate_ansi_code(&[$($codes),*])) };
        }

        if let Action::Change(ext_color) = self.foreground {
            match ext_color {
                ExtColor::Normal => push_code!(DEFAULT_FOREGROUND),
                ExtColor::Color(color) => match color.intensity {
                    Intensity::Normal => push_code!(SET_FOREGROUND_BASE + color.base.index()),
                    Intensity::Bright => push_code!(SET_BRIGHT_FOREGROUND_BASE + color.base.index()),
                },
            }
        }

        if let Action::Change(ext_color) = self.background {
            match ext_color {
                ExtColor::Normal => push_code!(DEFAULT_BACKGROUND),
                ExtColor::Color(color) => match color.intensity {
                    Intensity::Normal => push_code!(SET_BACKGROUND_BASE + color.base.index()),
                    Intensity::Bright => push_code!(SET_BRIGHT_BACKGROUND_BASE + color.base.index()),
                },
            }
        }

        match self.bold {
            Action::Change(true) => push_code!(BOLD),
            Action::Change(false) => push_code!(NO_BOLD),
            _ => (),
        }

        match self.underline {
            Action::Change(true) => push_code!(UNDERLINE),
            Action::Change(false) => push_code!(NO_UNDERLINE),
            _ => (),
        }

        match self.italics {
            Action::Change(true) => push_code!(ITALIC),
            Action::Change(false) => push_code!(NO_ITALIC),
            _ => (),
        }

        match self.blink {
            Action::Change(true) => push_code!(BLINK),
            Action::Change(false) => push_code!(NO_BLINK),
            _ => (),
        }

        output
    }
}

#[derive(Debug, PartialEq)]
pub enum Action<T> {
    None,
    Keep(T),
    Change(T),
}

#[cfg(feature = "terminfo")]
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
        macro_rules! color {
            ($kind:ident $intensity:ident $base_color:ident) => {
                Ok(Change::$kind(Color::new(BaseColor::$base_color, Intensity::$intensity)))
            };
        }

        match input {
            "s" | "strong" | "bold" | "em" => Ok(Change::Bold),
            "u" | "underline" => Ok(Change::Underline),
            "i" | "italic" | "italics" => Ok(Change::Italics),
            "blink" => Ok(Change::Blink),

            "k" | "black"   => color!(Foreground Normal Black),
            "r" | "red"     => color!(Foreground Normal Red),
            "g" | "green"   => color!(Foreground Normal Green),
            "y" | "yellow"  => color!(Foreground Normal Yellow),
            "b" | "blue"    => color!(Foreground Normal Blue),
            "m" | "magenta" => color!(Foreground Normal Magenta),
            "c" | "cyan"    => color!(Foreground Normal Cyan),
            "w" | "white"   => color!(Foreground Normal White),

            "k!" | "black!" | "bright-black"     => color!(Foreground Bright Black),
            "r!" | "red!" | "bright-red"         => color!(Foreground Bright Red),
            "g!" | "green!" | "bright-green"     => color!(Foreground Bright Green),
            "y!" | "yellow!" | "bright-yellow"   => color!(Foreground Bright Yellow),
            "b!" | "blue!" | "bright-blue"       => color!(Foreground Bright Blue),
            "m!" | "magenta!" | "bright-magenta" => color!(Foreground Bright Magenta),
            "c!" | "cyan!" | "bright-cyan"       => color!(Foreground Bright Cyan),
            "w!" | "white!" | "bright-white"     => color!(Foreground Bright White),

            "K" | "bg-black"   => color!(Background Normal Black),
            "R" | "bg-red"     => color!(Background Normal Red),
            "G" | "bg-green"   => color!(Background Normal Green),
            "Y" | "bg-yellow"  => color!(Background Normal Yellow),
            "B" | "bg-blue"    => color!(Background Normal Blue),
            "M" | "bg-magenta" => color!(Background Normal Magenta),
            "C" | "bg-cyan"    => color!(Background Normal Cyan),
            "W" | "bg-white"   => color!(Background Normal White),

            "K!" | "bg-black!" | "bg-bright-black"     => color!(Background Bright Black),
            "R!" | "bg-red!" | "bg-bright-red"         => color!(Background Bright Red),
            "G!" | "bg-green!" | "bg-bright-green"     => color!(Background Bright Green),
            "Y!" | "bg-yellow!" | "bg-bright-yellow"   => color!(Background Bright Yellow),
            "B!" | "bg-blue!" | "bg-bright-blue"       => color!(Background Bright Blue),
            "M!" | "bg-magenta!" | "bg-bright-magenta" => color!(Background Bright Magenta),
            "C!" | "bg-cyan!" | "bg-bright-cyan"       => color!(Background Bright Cyan),
            "W!" | "bg-white!" | "bg-bright-white"     => color!(Background Bright White),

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

    #[cfg(feature = "terminfo")]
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
    #[cfg(not(feature = "terminfo"))]
    pub fn index(&self) -> u8 {
        match self {
            Self::Black => 0,
            Self::Red => 1,
            Self::Green => 2,
            Self::Yellow => 3,
            Self::Blue => 4,
            Self::Magenta => 5,
            Self::Cyan => 6,
            Self::White => 7,
        }
    }

    #[cfg(feature = "terminfo")]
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
    #[cfg(feature = "terminfo")]
    use super::*;
    #[cfg(feature = "terminfo")]
    use crate::parse::color_context::*;

    #[test]
    #[cfg(feature = "terminfo")]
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
    #[cfg(feature = "terminfo")]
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
    #[cfg(feature = "terminfo")]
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
