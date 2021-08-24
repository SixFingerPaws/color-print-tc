macro_rules! or {
    ($($expr:expr),* $(,)?) => {
        $($expr)||*
    };
}
