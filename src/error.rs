//! Error management
//!
//! Parsers are generic over their error type, requiring that it implements
//! the `error::ParseError<Input>` trait.
use crate::internal::{Err, Mode, OutputMode, PResult, Parser};
use crate::lib::std::fmt;
#[cfg(feature = "alloc")]
use crate::alloc::borrow::ToOwned;
#[cfg(feature = "std")]
use crate::internal::IResult;
/// This trait must be implemented by the error type of a nom parser.
///
/// There are already implementations of it for `(Input, ErrorKind)`
/// and `Error<Input>`.
///
/// It provides methods to create an error from some combinators,
/// and combine existing errors in combinators like `alt`.
pub trait ParseError<I>: Sized {
    /// Creates an error from the input position and an [ErrorKind]
    fn from_error_kind(input: I, kind: ErrorKind) -> Self;
    /// Combines an existing error with a new one created from the input
    /// position and an [ErrorKind]. This is useful when backtracking
    /// through a parse tree, accumulating error context on the way
    fn append(input: I, kind: ErrorKind, other: Self) -> Self;
    /// Creates an error from an input position and an expected character
    fn from_char(input: I, _: char) -> Self {
        Self::from_error_kind(input, ErrorKind::Char)
    }
    /// Combines two existing errors. This function is used to compare errors
    /// generated in various branches of `alt`.
    fn or(self, other: Self) -> Self {
        other
    }
}
/// This trait is required by the `context` combinator to add a static string
/// to an existing error
pub trait ContextError<I>: Sized {
    /// Creates a new error from an input position, a static string and an existing error.
    /// This is used mainly in the [context] combinator, to add user friendly information
    /// to errors when backtracking through a parse tree
    fn add_context(_input: I, _ctx: &'static str, other: Self) -> Self {
        other
    }
}
/// This trait is required by the `map_res` combinator to integrate
/// error types from external functions, like [std::str::FromStr]
pub trait FromExternalError<I, E> {
    /// Creates a new error from an input position, an [ErrorKind] indicating the
    /// wrapping parser, and an external error
    fn from_external_error(input: I, kind: ErrorKind, e: E) -> Self;
}
/// default error type, only contains the error's location and code
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Error<I> {
    /// position of the error in the input data
    pub input: I,
    /// nom error code
    pub code: ErrorKind,
}
impl<I> Error<I> {
    /// creates a new basic error
    pub fn new(input: I, code: ErrorKind) -> Error<I> {
        panic!("STUB: not implemented");
    }
}
impl<I> ParseError<I> for Error<I> {
    fn from_error_kind(input: I, kind: ErrorKind) -> Self {
        panic!("STUB: not implemented");
    }
    fn append(_: I, _: ErrorKind, other: Self) -> Self {
        panic!("STUB: not implemented");
    }
}
impl<I> ContextError<I> for Error<I> {}
impl<I, E> FromExternalError<I, E> for Error<I> {
    /// Create a new error from an input position and an external error
    fn from_external_error(input: I, kind: ErrorKind, _e: E) -> Self {
        panic!("STUB: not implemented");
    }
}
/// The Display implementation allows the std::error::Error implementation
impl<I: fmt::Display> fmt::Display for Error<I> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        panic!("STUB: not implemented");
    }
}
#[cfg(feature = "alloc")]
impl<I: ToOwned + ?Sized> Error<&I> {
    /// Converts `Error<&I>` into `Error<I::Owned>` by cloning.
    pub fn cloned(self) -> Error<I::Owned> {
        panic!("STUB: not implemented");
    }
}
#[cfg(feature = "alloc")]
impl<I: ToOwned + ?Sized> Error<&mut I> {
    /// Converts `Error<&mut I>` into `Error<I::Owned>` by cloning.
    pub fn cloned(self) -> Error<I::Owned> {
        panic!("STUB: not implemented");
    }
}
impl<I: Copy> Error<&I> {
    /// Converts `Error<&I>` into `Error<I>` by copying.
    pub fn copied(self) -> Error<I> {
        panic!("STUB: not implemented");
    }
}
impl<I: Copy> Error<&mut I> {
    /// Converts `Error<&mut I>` into `Error<I>` by copying.
    pub fn copied(self) -> Error<I> {
        panic!("STUB: not implemented");
    }
}
#[cfg(feature = "std")]
impl<I: fmt::Debug + fmt::Display> std::error::Error for Error<I> {}
#[cfg(feature = "alloc")]
#[cfg_attr(feature = "docsrs", doc(cfg(feature = "alloc")))]
impl From<Error<&[u8]>> for Error<crate::lib::std::vec::Vec<u8>> {
    fn from(value: Error<&[u8]>) -> Self {
        panic!("STUB: not implemented");
    }
}
#[cfg(feature = "alloc")]
#[cfg_attr(feature = "docsrs", doc(cfg(feature = "alloc")))]
impl From<Error<&str>> for Error<crate::lib::std::string::String> {
    fn from(value: Error<&str>) -> Self {
        panic!("STUB: not implemented");
    }
}
impl<I> ParseError<I> for (I, ErrorKind) {
    fn from_error_kind(input: I, kind: ErrorKind) -> Self {
        panic!("STUB: not implemented");
    }
    fn append(_: I, _: ErrorKind, other: Self) -> Self {
        panic!("STUB: not implemented");
    }
}
impl<I> ContextError<I> for (I, ErrorKind) {}
impl<I, E> FromExternalError<I, E> for (I, ErrorKind) {
    fn from_external_error(input: I, kind: ErrorKind, _e: E) -> Self {
        panic!("STUB: not implemented");
    }
}
impl<I> ParseError<I> for () {
    fn from_error_kind(_: I, _: ErrorKind) -> Self {
        panic!("STUB: not implemented");
    }
    fn append(_: I, _: ErrorKind, _: Self) -> Self {
        panic!("STUB: not implemented");
    }
}
impl<I> ContextError<I> for () {}
impl<I, E> FromExternalError<I, E> for () {
    fn from_external_error(_input: I, _kind: ErrorKind, _e: E) -> Self {
        panic!("STUB: not implemented");
    }
}
/// Creates an error from the input position and an [ErrorKind]
pub fn make_error<I, E: ParseError<I>>(input: I, kind: ErrorKind) -> E {
    panic!("STUB: not implemented");
}
/// Combines an existing error with a new one created from the input
/// position and an [ErrorKind]. This is useful when backtracking
/// through a parse tree, accumulating error context on the way
pub fn append_error<I, E: ParseError<I>>(input: I, kind: ErrorKind, other: E) -> E {
    panic!("STUB: not implemented");
}
/// Create a new error from an input position, a static string and an existing error.
/// This is used mainly in the [context] combinator, to add user friendly information
/// to errors when backtracking through a parse tree
pub fn context<F>(context: &'static str, parser: F) -> Context<F> {
    panic!("STUB: not implemented");
}
/// Parser implementation for [context]
pub struct Context<F> {
    context: &'static str,
    parser: F,
}
impl<I, F> Parser<I> for Context<F>
where
    I: Clone,
    F: Parser<I>,
    <F as Parser<I>>::Error: ContextError<I>,
{
    type Output = <F as Parser<I>>::Output;
    type Error = <F as Parser<I>>::Error;
    fn process<OM: OutputMode>(
        &mut self,
        input: I,
    ) -> PResult<OM, I, Self::Output, Self::Error> {
        panic!("STUB: not implemented");
    }
}
/// Indicates which parser returned an error
#[rustfmt::skip]
#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
#[allow(deprecated, missing_docs)]
pub enum ErrorKind {
    Tag,
    MapRes,
    MapOpt,
    Alt,
    IsNot,
    IsA,
    SeparatedList,
    SeparatedNonEmptyList,
    Many0,
    Many1,
    ManyTill,
    Count,
    TakeUntil,
    LengthValue,
    TagClosure,
    Alpha,
    Digit,
    HexDigit,
    OctDigit,
    BinDigit,
    AlphaNumeric,
    Space,
    MultiSpace,
    LengthValueFn,
    Eof,
    Switch,
    TagBits,
    OneOf,
    NoneOf,
    Char,
    CrLf,
    RegexpMatch,
    RegexpMatches,
    RegexpFind,
    RegexpCapture,
    RegexpCaptures,
    TakeWhile1,
    Complete,
    Fix,
    Escaped,
    EscapedTransform,
    NonEmpty,
    ManyMN,
    Not,
    Permutation,
    Verify,
    TakeTill1,
    TakeWhileMN,
    TooLarge,
    Many0Count,
    Many1Count,
    Float,
    Satisfy,
    Fail,
    Many,
    Fold,
    Precedence,
}
#[rustfmt::skip]
#[allow(deprecated)]
/// Converts an ErrorKind to a number
pub fn error_to_u32(e: &ErrorKind) -> u32 {
    panic!("STUB: not implemented");
}
impl ErrorKind {
    #[rustfmt::skip]
    #[allow(deprecated)]
    /// Converts an ErrorKind to a text description
    pub fn description(&self) -> &str {
        panic!("STUB: not implemented");
    }
}
/// Creates a parse error from a `nom::ErrorKind`
/// and the position in the input
#[allow(unused_variables)]
#[macro_export(local_inner_macros)]
macro_rules! error_position {
    ($input:expr, $code:expr $(,)?) => {
        { $crate::error::make_error($input, $code) }
    };
}
/// Creates a parse error from a `nom::ErrorKind`,
/// the position in the input and the next error in
/// the parsing tree
#[allow(unused_variables)]
#[macro_export(local_inner_macros)]
macro_rules! error_node_position {
    ($input:expr, $code:expr, $next:expr $(,)?) => {
        { $crate::error::append_error($input, $code, $next) }
    };
}
/// Prints a message and the input if the parser fails.
///
/// The message prints the `Error` or `Incomplete`
/// and the parser's calling code.
///
/// It also displays the input in hexdump format
///
/// ```rust
/// use nom::{IResult, error::dbg_dmp, bytes::complete::tag};
///
/// fn f(i: &[u8]) -> IResult<&[u8], &[u8]> {
///   dbg_dmp(tag("abcd"), "tag")(i)
/// }
///
///   let a = &b"efghijkl"[..];
///
/// // Will print the following message:
/// // Error(Position(0, [101, 102, 103, 104, 105, 106, 107, 108])) at l.5 by ' tag ! ( "abcd" ) '
/// // 00000000        65 66 67 68 69 6a 6b 6c         efghijkl
/// f(a);
/// ```
#[cfg(feature = "std")]
#[cfg_attr(feature = "docsrs", doc(cfg(feature = "std")))]
pub fn dbg_dmp<'a, F, O, E: std::fmt::Debug>(
    f: F,
    context: &'static str,
) -> impl Fn(&'a [u8]) -> IResult<&'a [u8], O, E>
where
    F: Fn(&'a [u8]) -> IResult<&'a [u8], O, E>,
{
    panic!("STUB: not implemented");
    #[allow(unreachable_code)]
    |_0: &'a [u8]| -> IResult<&'a [u8], O, E> { panic!("STUB: not implemented") }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn context_test() {
        use crate::{character::char, combinator::cut, internal::Needed};
        #[derive(Debug, PartialEq)]
        struct Error<I> {
            input: I,
            ctx: Option<&'static str>,
        }
        impl<I> ParseError<I> for Error<I> {
            fn from_error_kind(input: I, _kind: ErrorKind) -> Self {
                Self { input, ctx: None }
            }
            fn append(input: I, _kind: ErrorKind, other: Self) -> Self {
                Self { input, ctx: other.ctx }
            }
        }
        impl<I> ContextError<I> for Error<I> {
            fn add_context(input: I, ctx: &'static str, _other: Self) -> Self {
                Self { input, ctx: Some(ctx) }
            }
        }
        assert_eq!(
            context("ctx", char::< _, Error < _ >> ('a')).parse("abcd"), Ok(("bcd", 'a'))
        );
        assert_eq!(
            context("ctx", char::< _, Error < _ >> ('a')).parse(""),
            Err(Err::Incomplete(Needed::new(1)))
        );
        assert_eq!(
            context("ctx", char::< _, Error < _ >> ('a')).parse_complete(""),
            Err(Err::Error(Error { input : "", ctx : Some("ctx") }))
        );
        assert_eq!(
            context("ctx", cut(char::< _, Error < _ >> ('a'))).parse("bcd"),
            Err(Err::Failure(Error { input : "bcd", ctx : Some("ctx") }))
        );
    }
    #[cfg(feature = "alloc")]
    #[test]
    fn clone_error() {
        use crate::lib::std::string::String;
        let err = Error {
            code: ErrorKind::Eof,
            input: "test",
        };
        let _err: Error<String> = err.cloned();
    }
    #[test]
    fn copy_error() {
        let err = Error {
            code: ErrorKind::Eof,
            input: &0_u8,
        };
        let _err: Error<u8> = err.copied();
    }
}
