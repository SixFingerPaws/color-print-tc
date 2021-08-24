use color_print::{
    cprintln,
};

pub fn main() {
    // ansi_cprintln!("<red>Rouge</> <green;underline>Vert</> <blue>Bleu</>!!");
    cprintln!("<red>Ro<s>uge <u>sous</> ro</s>uge</>!!");
}
