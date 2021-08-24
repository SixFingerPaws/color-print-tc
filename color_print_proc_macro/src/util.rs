macro_rules! and {
    ($($expr:expr),* $(,)?) => {
        $($expr)&&*
    };
}

macro_rules! or {
    ($($expr:expr),* $(,)?) => {
        $($expr)||*
    };
}
