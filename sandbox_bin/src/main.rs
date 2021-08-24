use color_print::{
    ansi_cprintln,
};

pub fn main() {
    // ansi_cprintln!("<red>Rouge</> <green;underline>Vert</> <blue>Bleu</>!!");
    ansi_cprintln!("<red>Ro<s>uge <u>sous</> ro</s>uge</>!!");
}
