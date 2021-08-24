//! This library provides three macros:
//!
//!  - `cformat!(...)`
//!  - `cprint!(...)`
//!  - `cprintln!(...)`
//!
//! Each of them have the same syntax as `format!()`, `print!()` and `println!()` respectively, but
//! they accept an additional syntax: `<FOO>` where `FOO` is a color/style name.
//!
//! List of accepted color/style names:
//!
//! - `<bold>`
//! - `<blink>`
//! - `<italics>`
//! - `<reverse>`
//! - `<underline>`
//! - `<dim>`
//! - `<black>`
//! - `<red>`
//! - `<green>`
//! - `<yellow>`
//! - `<blue>`
//! - `<magenta>`
//! - `<cyan>`
//! - `<white>`
//! - `<bright-black>`
//! - `<bright-red>`
//! - `<bright-green>`
//! - `<bright-yellow>`
//! - `<bright-blue>`
//! - `<bright-magenta>`
//! - `<bright-cyan>`
//! - `<bright-white>`
//! - `<bg-black>`
//! - `<bg-red>`
//! - `<bg-green>`
//! - `<bg-yellow>`
//! - `<bg-blue>`
//! - `<bg-magenta>`
//! - `<bg-cyan>`
//! - `<bg-white>`
//! - `<bg-bright-black>`
//! - `<bg-bright-red>`
//! - `<bg-bright-green>`
//! - `<bg-bright-yellow>`
//! - `<bg-bright-blue>`
//! - `<bg-bright-magenta>`
//! - `<bg-bright-cyan>`
//! - `<bg-bright-white>`

#[cfg(feature = "terminfo")]
pub use color_print_proc_macro::{
    terminfo_cformat as cformat,
    terminfo_cprint as cprint,
    terminfo_cprintln as cprintln,
};

#[cfg(not(feature = "terminfo"))]
pub use color_print_proc_macro::{
    ansi_cformat as cformat,
    ansi_cprint as cprint,
    ansi_cprintln as cprintln,
};

#[cfg(feature = "terminfo")]
mod terminfo;
#[cfg(feature = "terminfo")]
pub use terminfo::*;
