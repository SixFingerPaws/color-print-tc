pub use color_print_proc_macro::{
    cformat,
    cprint,
    cprintln,
};

use lazy_static::lazy_static;
use terminfo::Database;

pub mod color;
pub mod style;
pub mod all_codes;

lazy_static! {
    static ref TERMINFO: Option<Database> = Database::from_env().ok();
}
