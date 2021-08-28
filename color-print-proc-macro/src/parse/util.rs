use super::nom_prelude::complete::*;
use super::{Parser, Result, Input, Error};

pub fn spaced<'a, P, V>(parser: P) -> impl Parser<'a, V>
where
    P: Parser<'a, V>,
{
    delimited(
        multispace0,
        parser,
        multispace0,
    )
}

pub fn spaced_tag<'a>(s: &'a str) -> impl Parser<'a, &'a str> {
    spaced(tag(s))
}

pub fn is_present<'a, P, V>(parser: P) -> impl Parser<'a, bool>
where
    P: Parser<'a, V>,
{
    map(opt(parser), |v| v.is_some())
}

pub fn function<'a, PV, N, P>(name: N, parser: P) -> impl Parser<'a, PV>
where
    N: Parser<'a, &'a str>,
    P: Parser<'a, PV>,
{
    preceded(
        word(name),
        delimited(
            spaced_tag("("),
            parser,
            spaced_tag(")"),
        )
    )
}

pub fn word<'a, P>(mut word_parser: P) -> impl Parser<'a, &'a str>
where
    P: Parser<'a, &'a str>,
{
    move |input| {
        let (input, word) = alpha1(input)?;
        match word_parser(word) {
            Ok((_, parsed_word)) => {
                if word == parsed_word {
                    Ok((input, word))
                } else {
                    Err(Err::Error(Error::new(input, ErrorKind::Alpha, None)))
                }
            }
            Err(e) => Err(e),
        }
    }
}

pub fn uppercase_word<'a>(input: Input<'a>) -> Result<'a, &'a str> {
    let (input, word) = alpha1(input)?;
    if word.chars().all(|c| c >= 'A' && c <= 'Z') {
        Ok((input, word))
    } else {
        Err(Err::Error(Error::new(input, ErrorKind::Alpha, None)))
    }
}

pub fn lowercase_word<'a>(input: Input<'a>) -> Result<'a, &'a str> {
    let (input, word) = alpha1(input)?;
    if word.chars().all(|c| c >= 'a' && c <= 'z') {
        Ok((input, word))
    } else {
        Err(Err::Error(Error::new(input, ErrorKind::Alpha, None)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_uppercase_word() {
        let input = "foo";
        assert!(uppercase_word(input).is_err());
        let input = "FOOfoo";
        assert!(uppercase_word(input).is_err());
        let input = "FOO";
        assert!(uppercase_word(input).is_ok());
        let input = "FOO;;";
        assert!(uppercase_word(input).is_ok());
    }
}
