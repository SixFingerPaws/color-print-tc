pub mod color_tag;
mod nom_prelude;

use nom_prelude::IResult;

type Input<'a> = &'a str;
type ParseResult<'a, V> = IResult<Input<'a>, V>;

trait Parser<'a, V>: FnMut(Input<'a>) -> ParseResult<'a, V> {}

impl<'a, V, F> Parser<'a, V> for F
    where F: FnMut(Input<'a>) -> ParseResult<'a, V>
{}
