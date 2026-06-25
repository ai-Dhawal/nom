//! Character specific parsers and combinators
//!
//! Functions recognizing specific characters
use core::marker::PhantomData;
use crate::error::ErrorKind;
use crate::FindToken;
use crate::IsStreaming;
use crate::Mode;
use crate::{error::ParseError, AsChar, Err, IResult, Input, Needed, Parser};
#[cfg(test)]
mod tests;
pub mod complete;
pub mod streaming;
#[inline]
#[doc(hidden)]
#[deprecated(since = "8.0.0", note = "Replaced with `AsChar::is_alpha`")]
pub fn is_alphabetic(chr: u8) -> bool {
    panic!("STUB: not implemented");
}
#[inline]
#[doc(hidden)]
#[deprecated(since = "8.0.0", note = "Replaced with `AsChar::is_dec_digit`")]
pub fn is_digit(chr: u8) -> bool {
    panic!("STUB: not implemented");
}
#[inline]
#[doc(hidden)]
#[deprecated(since = "8.0.0", note = "Replaced with `AsChar::is_hex_digit`")]
pub fn is_hex_digit(chr: u8) -> bool {
    panic!("STUB: not implemented");
}
#[inline]
#[doc(hidden)]
#[deprecated(since = "8.0.0", note = "Replaced with `AsChar::is_oct_digit`")]
pub fn is_oct_digit(chr: u8) -> bool {
    panic!("STUB: not implemented");
}
/// Tests if byte is ASCII binary digit: 0-1
///
/// # Example
///
/// ```
/// # use nom::character::is_bin_digit;
/// assert_eq!(is_bin_digit(b'a'), false);
/// assert_eq!(is_bin_digit(b'2'), false);
/// assert_eq!(is_bin_digit(b'0'), true);
/// assert_eq!(is_bin_digit(b'1'), true);
/// ```
#[inline]
pub fn is_bin_digit(chr: u8) -> bool {
    panic!("STUB: not implemented");
}
#[inline]
#[doc(hidden)]
#[deprecated(since = "8.0.0", note = "Replaced with `AsChar::is_alphanum`")]
pub fn is_alphanumeric(chr: u8) -> bool {
    panic!("STUB: not implemented");
}
#[inline]
#[doc(hidden)]
#[deprecated(since = "8.0.0", note = "Replaced with `AsChar::is_space`")]
pub fn is_space(chr: u8) -> bool {
    panic!("STUB: not implemented");
}
#[inline]
#[doc(hidden)]
#[deprecated(since = "8.0.0", note = "Replaced with `AsChar::is_newline`")]
pub fn is_newline(chr: u8) -> bool {
    panic!("STUB: not implemented");
}
/// Recognizes one character.
///
/// # Example
///
/// ```
/// # use nom::{Err, error::{ErrorKind, Error}, Needed, IResult};
/// # use nom::character::streaming::char;
/// fn parser(i: &str) -> IResult<&str, char> {
///     char('a')(i)
/// }
/// assert_eq!(parser("abc"), Ok(("bc", 'a')));
/// assert_eq!(parser("bc"), Err(Err::Error(Error::new("bc", ErrorKind::Char))));
/// assert_eq!(parser(""), Err(Err::Incomplete(Needed::new(1))));
/// ```
pub fn char<I, Error: ParseError<I>>(
    c: char,
) -> impl Parser<I, Output = char, Error = Error>
where
    I: Input,
    <I as Input>::Item: AsChar,
{
    panic!("STUB: not implemented");
    #[allow(unreachable_code)] loop {}
}
/// Parser implementation for [char()]
pub struct Char<E> {
    c: char,
    e: PhantomData<E>,
}
impl<I, Error: ParseError<I>> Parser<I> for Char<Error>
where
    I: Input,
    <I as Input>::Item: AsChar,
{
    type Output = char;
    type Error = Error;
    #[inline(always)]
    fn process<OM: crate::OutputMode>(
        &mut self,
        i: I,
    ) -> crate::PResult<OM, I, Self::Output, Self::Error> {
        panic!("STUB: not implemented");
    }
}
/// Recognizes one character and checks that it satisfies a predicate
///
/// # Example
///
/// ```
/// # use nom::{Err, error::{ErrorKind, Error}, Needed, IResult};
/// # use nom::character::complete::satisfy;
/// fn parser(i: &str) -> IResult<&str, char> {
///     satisfy(|c| c == 'a' || c == 'b')(i)
/// }
/// assert_eq!(parser("abc"), Ok(("bc", 'a')));
/// assert_eq!(parser("cd"), Err(Err::Error(Error::new("cd", ErrorKind::Satisfy))));
/// assert_eq!(parser(""), Err(Err::Error(Error::new("", ErrorKind::Satisfy))));
/// ```
pub fn satisfy<F, I, Error: ParseError<I>>(
    predicate: F,
) -> impl Parser<I, Output = char, Error = Error>
where
    I: Input,
    <I as Input>::Item: AsChar,
    F: Fn(char) -> bool,
{
    panic!("STUB: not implemented");
    #[allow(unreachable_code)] loop {}
}
/// Parser implementation for [satisfy]
pub struct Satisfy<F, MakeError> {
    predicate: F,
    make_error: MakeError,
}
impl<I, Error: ParseError<I>, F, MakeError> Parser<I> for Satisfy<F, MakeError>
where
    I: Input,
    <I as Input>::Item: AsChar,
    F: Fn(char) -> bool,
    MakeError: Fn(I) -> Error,
{
    type Output = char;
    type Error = Error;
    #[inline(always)]
    fn process<OM: crate::OutputMode>(
        &mut self,
        i: I,
    ) -> crate::PResult<OM, I, Self::Output, Self::Error> {
        panic!("STUB: not implemented");
    }
}
/// Recognizes one of the provided characters.
///
/// # Example
///
/// ```
/// # use nom::{Err, error::ErrorKind};
/// # use nom::character::complete::one_of;
/// assert_eq!(one_of::<_, _, (&str, ErrorKind)>("abc")("b"), Ok(("", 'b')));
/// assert_eq!(one_of::<_, _, (&str, ErrorKind)>("a")("bc"), Err(Err::Error(("bc", ErrorKind::OneOf))));
/// assert_eq!(one_of::<_, _, (&str, ErrorKind)>("a")(""), Err(Err::Error(("", ErrorKind::OneOf))));
/// ```
pub fn one_of<I, T, Error: ParseError<I>>(
    list: T,
) -> impl Parser<I, Output = char, Error = Error>
where
    I: Input,
    <I as Input>::Item: AsChar,
    T: FindToken<char>,
{
    panic!("STUB: not implemented");
    #[allow(unreachable_code)] loop {}
}
///
/// # Example
///
/// ```
/// # use nom::{Err, error::ErrorKind, Needed};
/// # use nom::character::streaming::none_of;
/// assert_eq!(none_of::<_, _, (_, ErrorKind)>("abc")("z"), Ok(("", 'z')));
/// assert_eq!(none_of::<_, _, (_, ErrorKind)>("ab")("a"), Err(Err::Error(("a", ErrorKind::NoneOf))));
/// assert_eq!(none_of::<_, _, (_, ErrorKind)>("a")(""), Err(Err::Incomplete(Needed::Unknown)));
/// ```
pub fn none_of<I, T, Error: ParseError<I>>(
    list: T,
) -> impl Parser<I, Output = char, Error = Error>
where
    I: Input,
    <I as Input>::Item: AsChar,
    T: FindToken<char>,
{
    panic!("STUB: not implemented");
    #[allow(unreachable_code)] loop {}
}
/// accept a `str`, but not a `&[u8]`, unlike many other nom parsers.
///
/// # Example
///
/// ```
/// # use nom::{character::complete::anychar, Err, error::{Error, ErrorKind}, IResult};
/// fn parser(input: &str) -> IResult<&str, char> {
///     anychar(input)
/// }
///
/// assert_eq!(parser("abc"), Ok(("bc",'a')));
/// assert_eq!(parser(""), Err(Err::Error(Error::new("", ErrorKind::Eof))));
/// ```
pub fn anychar<T, E: ParseError<T>>(input: T) -> IResult<T, char, E>
where
    T: Input,
    <T as Input>::Item: AsChar,
{
    panic!("STUB: not implemented");
}
/// Parser implementation for char
pub struct AnyChar<E> {
    e: PhantomData<E>,
}
impl<I, Error: ParseError<I>> Parser<I> for AnyChar<Error>
where
    I: Input,
    <I as Input>::Item: AsChar,
{
    type Output = char;
    type Error = Error;
    fn process<OM: crate::OutputMode>(
        &mut self,
        i: I,
    ) -> crate::PResult<OM, I, Self::Output, Self::Error> {
        panic!("STUB: not implemented");
    }
}
/// Recognizes one or more ASCII numerical characters: 0-9
///
/// *Streaming version*: Will return `Err(nom::Err::Incomplete(_))` if there's not enough input data,
/// or if no terminating token is found (a non digit character).
/// # Example
///
/// ```
/// # use nom::{Err, error::ErrorKind, IResult, Needed};
/// # use nom::character::streaming::digit1;
/// assert_eq!(digit1::<_, (_, ErrorKind)>("21c"), Ok(("c", "21")));
/// assert_eq!(digit1::<_, (_, ErrorKind)>("c1"), Err(Err::Error(("c1", ErrorKind::Digit))));
/// assert_eq!(digit1::<_, (_, ErrorKind)>(""), Err(Err::Incomplete(Needed::new(1))));
/// ```
pub fn digit1<T, E: ParseError<T>>() -> impl Parser<T, Output = T, Error = E>
where
    T: Input,
    <T as Input>::Item: AsChar,
{
    panic!("STUB: not implemented");
    #[allow(unreachable_code)] loop {}
}
/// Parser implementation for [digit1]
pub struct Digit1<E> {
    e: PhantomData<E>,
}
impl<I: Input, E: ParseError<I>> Parser<I> for Digit1<E>
where
    <I as Input>::Item: AsChar,
{
    type Output = I;
    type Error = E;
    #[inline]
    fn process<OM: crate::OutputMode>(
        &mut self,
        input: I,
    ) -> crate::PResult<OM, I, Self::Output, Self::Error> {
        panic!("STUB: not implemented");
    }
}
/// Recognizes zero or more spaces, tabs, carriage returns and line feeds.
///
/// *Streaming version*: Will return `Err(nom::Err::Incomplete(_))` if there's not enough input data,
/// or if no terminating token is found (a non space character).
/// # Example
///
/// ```
/// # use nom::{Err, error::ErrorKind, IResult, Needed};
/// # use nom::character::streaming::multispace0;
/// assert_eq!(multispace0::<_, (_, ErrorKind)>(" \t\n\r21c"), Ok(("21c", " \t\n\r")));
/// assert_eq!(multispace0::<_, (_, ErrorKind)>("Z21c"), Ok(("Z21c", "")));
/// assert_eq!(multispace0::<_, (_, ErrorKind)>(""), Err(Err::Incomplete(Needed::new(1))));
/// ```
pub fn multispace0<T, E: ParseError<T>>() -> impl Parser<T, Output = T, Error = E>
where
    T: Input,
    <T as Input>::Item: AsChar,
{
    panic!("STUB: not implemented");
    #[allow(unreachable_code)] loop {}
}
/// Parser implementation for [multispace0()]
pub struct MultiSpace0<E> {
    e: PhantomData<E>,
}
impl<I, Error: ParseError<I>> Parser<I> for MultiSpace0<Error>
where
    I: Input,
    <I as Input>::Item: AsChar,
{
    type Output = I;
    type Error = Error;
    fn process<OM: crate::OutputMode>(
        &mut self,
        i: I,
    ) -> crate::PResult<OM, I, Self::Output, Self::Error> {
        panic!("STUB: not implemented");
    }
}
