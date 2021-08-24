macro_rules! and {
    ($($expr:expr),* $(,)?) => {
        $($expr)&&*
    };
}

#[cfg(feature = "terminfo")]
macro_rules! or {
    ($($expr:expr),* $(,)?) => {
        $($expr)||*
    };
}
