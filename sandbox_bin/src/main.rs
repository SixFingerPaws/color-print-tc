use color_print::{
    terminfo_cprintln,
};

pub fn main() {
    terminfo_cprintln!("<red!>Rouge</> <green!;underline>Vert</> <blue!>Bleu</>!!");
}
