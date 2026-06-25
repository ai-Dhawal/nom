//! Traits input types have to implement to work with nom combinators
use core::iter::Enumerate;
use core::str::CharIndices;
use crate::error::{ErrorKind, ParseError};
use crate::internal::{Err, IResult, Needed};
use crate::lib::std::iter::Copied;
use crate::lib::std::ops::{
    Bound, Range, RangeBounds, RangeFrom, RangeFull, RangeInclusive, RangeTo,
    RangeToInclusive,
};
use crate::lib::std::slice::Iter;
use crate::lib::std::str::from_utf8;
use crate::lib::std::str::Chars;
use crate::lib::std::str::FromStr;
use crate::IsStreaming;
use crate::Mode;
#[cfg(feature = "alloc")]
use crate::lib::std::string::String;
#[cfg(feature = "alloc")]
use crate::lib::std::vec::Vec;
/// Parser input types must implement this trait
pub trait Input: Clone + Sized {
    /// The current input type is a sequence of that `Item` type.
    ///
    /// Example: `u8` for `&[u8]` or `char` for `&str`
    type Item;
    /// An iterator over the input type, producing the item
    type Iter: Iterator<Item = Self::Item>;
    /// An iterator over the input type, producing the item and its byte position
    /// If we're iterating over `&str`, the position
    /// corresponds to the byte index of the character
    type IterIndices: Iterator<Item = (usize, Self::Item)>;
    /// Calculates the input length, as indicated by its name,
    /// and the name of the trait itself
    fn input_len(&self) -> usize;
    /// Returns a slice of `index` bytes. panics if index > length
    fn take(&self, index: usize) -> Self;
    /// Returns a slice starting at `index` bytes. panics if index > length
    fn take_from(&self, index: usize) -> Self;
    /// Split the stream at the `index` byte offset. panics if index > length
    fn take_split(&self, index: usize) -> (Self, Self);
    /// Returns the byte position of the first element satisfying the predicate
    fn position<P>(&self, predicate: P) -> Option<usize>
    where
        P: Fn(Self::Item) -> bool;
    /// Returns an iterator over the elements
    fn iter_elements(&self) -> Self::Iter;
    /// Returns an iterator over the elements and their byte offsets
    fn iter_indices(&self) -> Self::IterIndices;
    /// Get the byte offset from the element's position in the stream
    fn slice_index(&self, count: usize) -> Result<usize, Needed>;
    /// Looks for the first element of the input type for which the condition returns true,
    /// and returns the input up to this position.
    ///
    /// *streaming version*: If no element is found matching the condition, this will return `Incomplete`
    fn split_at_position<P, E: ParseError<Self>>(
        &self,
        predicate: P,
    ) -> IResult<Self, Self, E>
    where
        P: Fn(Self::Item) -> bool,
    {
        match self.position(predicate) {
            Some(n) => Ok(self.take_split(n)),
            None => Err(Err::Incomplete(Needed::new(1))),
        }
    }
    /// Looks for the first element of the input type for which the condition returns true
    /// and returns the input up to this position.
    ///
    /// Fails if the produced slice is empty.
    ///
    /// *streaming version*: If no element is found matching the condition, this will return `Incomplete`
    fn split_at_position1<P, E: ParseError<Self>>(
        &self,
        predicate: P,
        e: ErrorKind,
    ) -> IResult<Self, Self, E>
    where
        P: Fn(Self::Item) -> bool,
    {
        match self.position(predicate) {
            Some(0) => Err(Err::Error(E::from_error_kind(self.clone(), e))),
            Some(n) => Ok(self.take_split(n)),
            None => Err(Err::Incomplete(Needed::new(1))),
        }
    }
    /// Looks for the first element of the input type for which the condition returns true,
    /// and returns the input up to this position.
    ///
    /// *complete version*: If no element is found matching the condition, this will return the whole input
    fn split_at_position_complete<P, E: ParseError<Self>>(
        &self,
        predicate: P,
    ) -> IResult<Self, Self, E>
    where
        P: Fn(Self::Item) -> bool,
    {
        match self.split_at_position(predicate) {
            Err(Err::Incomplete(_)) => Ok(self.take_split(self.input_len())),
            res => res,
        }
    }
    /// Looks for the first element of the input type for which the condition returns true
    /// and returns the input up to this position.
    ///
    /// Fails if the produced slice is empty.
    ///
    /// *complete version*: If no element is found matching the condition, this will return the whole input
    fn split_at_position1_complete<P, E: ParseError<Self>>(
        &self,
        predicate: P,
        e: ErrorKind,
    ) -> IResult<Self, Self, E>
    where
        P: Fn(Self::Item) -> bool,
    {
        match self.split_at_position1(predicate, e) {
            Err(Err::Incomplete(_)) => {
                if self.input_len() == 0 {
                    Err(Err::Error(E::from_error_kind(self.clone(), e)))
                } else {
                    Ok(self.take_split(self.input_len()))
                }
            }
            res => res,
        }
    }
    /// mode version of split_at_position
    fn split_at_position_mode<OM: crate::OutputMode, P, E: ParseError<Self>>(
        &self,
        predicate: P,
    ) -> crate::PResult<OM, Self, Self, E>
    where
        P: Fn(Self::Item) -> bool,
    {
        match self.position(predicate) {
            Some(n) => Ok((self.take_from(n), OM::Output::bind(|| self.take(n)))),
            None => {
                if OM::Incomplete::is_streaming() {
                    Err(Err::Incomplete(Needed::new(1)))
                } else {
                    let len = self.input_len();
                    Ok((self.take_from(len), OM::Output::bind(|| self.take(len))))
                }
            }
        }
    }
    /// mode version of split_at_position
    fn split_at_position_mode1<OM: crate::OutputMode, P, E: ParseError<Self>>(
        &self,
        predicate: P,
        e: ErrorKind,
    ) -> crate::PResult<OM, Self, Self, E>
    where
        P: Fn(Self::Item) -> bool,
    {
        match self.position(predicate) {
            Some(0) => {
                Err(
                    Err::Error(
                        OM::Error::bind(|| { E::from_error_kind(self.clone(), e) }),
                    ),
                )
            }
            Some(n) => Ok((self.take_from(n), OM::Output::bind(|| self.take(n)))),
            None => {
                if OM::Incomplete::is_streaming() {
                    Err(Err::Incomplete(Needed::new(1)))
                } else {
                    let len = self.input_len();
                    if len == 0 {
                        Err(
                            Err::Error(
                                OM::Error::bind(|| { E::from_error_kind(self.clone(), e) }),
                            ),
                        )
                    } else {
                        Ok((self.take_from(len), OM::Output::bind(|| self.take(len))))
                    }
                }
            }
        }
    }
}
impl<'a> Input for &'a [u8] {
    type Item = u8;
    type Iter = Copied<Iter<'a, u8>>;
    type IterIndices = Enumerate<Self::Iter>;
    fn input_len(&self) -> usize {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn take(&self, index: usize) -> Self {
        panic!("STUB: not implemented");
    }
    fn take_from(&self, index: usize) -> Self {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn take_split(&self, index: usize) -> (Self, Self) {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn position<P>(&self, predicate: P) -> Option<usize>
    where
        P: Fn(Self::Item) -> bool,
    {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn iter_elements(&self) -> Self::Iter {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn iter_indices(&self) -> Self::IterIndices {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn slice_index(&self, count: usize) -> Result<usize, Needed> {
        panic!("STUB: not implemented");
    }
    #[inline(always)]
    fn split_at_position<P, E: ParseError<Self>>(
        &self,
        predicate: P,
    ) -> IResult<Self, Self, E>
    where
        P: Fn(Self::Item) -> bool,
    {
        panic!("STUB: not implemented");
    }
    #[inline(always)]
    fn split_at_position1<P, E: ParseError<Self>>(
        &self,
        predicate: P,
        e: ErrorKind,
    ) -> IResult<Self, Self, E>
    where
        P: Fn(Self::Item) -> bool,
    {
        panic!("STUB: not implemented");
    }
    fn split_at_position_complete<P, E: ParseError<Self>>(
        &self,
        predicate: P,
    ) -> IResult<Self, Self, E>
    where
        P: Fn(Self::Item) -> bool,
    {
        panic!("STUB: not implemented");
    }
    #[inline(always)]
    fn split_at_position1_complete<P, E: ParseError<Self>>(
        &self,
        predicate: P,
        e: ErrorKind,
    ) -> IResult<Self, Self, E>
    where
        P: Fn(Self::Item) -> bool,
    {
        panic!("STUB: not implemented");
    }
    /// mode version of split_at_position
    #[inline(always)]
    fn split_at_position_mode<OM: crate::OutputMode, P, E: ParseError<Self>>(
        &self,
        predicate: P,
    ) -> crate::PResult<OM, Self, Self, E>
    where
        P: Fn(Self::Item) -> bool,
    {
        panic!("STUB: not implemented");
    }
    /// mode version of split_at_position
    #[inline(always)]
    fn split_at_position_mode1<OM: crate::OutputMode, P, E: ParseError<Self>>(
        &self,
        predicate: P,
        e: ErrorKind,
    ) -> crate::PResult<OM, Self, Self, E>
    where
        P: Fn(Self::Item) -> bool,
    {
        panic!("STUB: not implemented");
    }
}
impl<'a> Input for &'a str {
    type Item = char;
    type Iter = Chars<'a>;
    type IterIndices = CharIndices<'a>;
    fn input_len(&self) -> usize {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn take(&self, index: usize) -> Self {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn take_from(&self, index: usize) -> Self {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn take_split(&self, index: usize) -> (Self, Self) {
        panic!("STUB: not implemented");
    }
    fn position<P>(&self, predicate: P) -> Option<usize>
    where
        P: Fn(Self::Item) -> bool,
    {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn iter_elements(&self) -> Self::Iter {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn iter_indices(&self) -> Self::IterIndices {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn slice_index(&self, count: usize) -> Result<usize, Needed> {
        panic!("STUB: not implemented");
    }
    #[inline(always)]
    fn split_at_position<P, E: ParseError<Self>>(
        &self,
        predicate: P,
    ) -> IResult<Self, Self, E>
    where
        P: Fn(Self::Item) -> bool,
    {
        panic!("STUB: not implemented");
    }
    #[inline(always)]
    fn split_at_position1<P, E: ParseError<Self>>(
        &self,
        predicate: P,
        e: ErrorKind,
    ) -> IResult<Self, Self, E>
    where
        P: Fn(Self::Item) -> bool,
    {
        panic!("STUB: not implemented");
    }
    #[inline(always)]
    fn split_at_position_complete<P, E: ParseError<Self>>(
        &self,
        predicate: P,
    ) -> IResult<Self, Self, E>
    where
        P: Fn(Self::Item) -> bool,
    {
        panic!("STUB: not implemented");
    }
    #[inline(always)]
    fn split_at_position1_complete<P, E: ParseError<Self>>(
        &self,
        predicate: P,
        e: ErrorKind,
    ) -> IResult<Self, Self, E>
    where
        P: Fn(Self::Item) -> bool,
    {
        panic!("STUB: not implemented");
    }
    /// mode version of split_at_position
    #[inline(always)]
    fn split_at_position_mode<OM: crate::OutputMode, P, E: ParseError<Self>>(
        &self,
        predicate: P,
    ) -> crate::PResult<OM, Self, Self, E>
    where
        P: Fn(Self::Item) -> bool,
    {
        panic!("STUB: not implemented");
    }
    /// mode version of split_at_position
    #[inline(always)]
    fn split_at_position_mode1<OM: crate::OutputMode, P, E: ParseError<Self>>(
        &self,
        predicate: P,
        e: ErrorKind,
    ) -> crate::PResult<OM, Self, Self, E>
    where
        P: Fn(Self::Item) -> bool,
    {
        panic!("STUB: not implemented");
    }
}
/// Useful functions to calculate the offset between slices and show a hexdump of a slice
pub trait Offset {
    /// Offset between the first byte of self and the first byte of the argument
    /// the argument must be a part of self, otherwise this can fail with arithmetic
    /// underflows as it compares byte offsets
    fn offset(&self, second: &Self) -> usize;
}
impl Offset for [u8] {
    fn offset(&self, second: &Self) -> usize {
        panic!("STUB: not implemented");
    }
}
impl<'a> Offset for &'a [u8] {
    fn offset(&self, second: &Self) -> usize {
        panic!("STUB: not implemented");
    }
}
impl Offset for str {
    fn offset(&self, second: &Self) -> usize {
        panic!("STUB: not implemented");
    }
}
impl<'a> Offset for &'a str {
    fn offset(&self, second: &Self) -> usize {
        panic!("STUB: not implemented");
    }
}
/// Helper trait for types that can be viewed as a byte slice
pub trait AsBytes {
    /// Casts the input type to a byte slice
    fn as_bytes(&self) -> &[u8];
}
impl<'a> AsBytes for &'a str {
    #[inline(always)]
    fn as_bytes(&self) -> &[u8] {
        panic!("STUB: not implemented");
    }
}
impl AsBytes for str {
    #[inline(always)]
    fn as_bytes(&self) -> &[u8] {
        panic!("STUB: not implemented");
    }
}
impl<'a> AsBytes for &'a [u8] {
    #[inline(always)]
    fn as_bytes(&self) -> &[u8] {
        panic!("STUB: not implemented");
    }
}
impl AsBytes for [u8] {
    #[inline(always)]
    fn as_bytes(&self) -> &[u8] {
        panic!("STUB: not implemented");
    }
}
impl<'a, const N: usize> AsBytes for &'a [u8; N] {
    #[inline(always)]
    fn as_bytes(&self) -> &[u8] {
        panic!("STUB: not implemented");
    }
}
impl<const N: usize> AsBytes for [u8; N] {
    #[inline(always)]
    fn as_bytes(&self) -> &[u8] {
        panic!("STUB: not implemented");
    }
}
/// Transforms common types to a char for basic token parsing
#[allow(clippy::len_without_is_empty)]
pub trait AsChar: Copy {
    /// makes a char from self
    fn as_char(self) -> char;
    /// Tests that self is an alphabetic character
    ///
    /// Warning: for `&str` it recognizes alphabetic
    /// characters outside of the 52 ASCII letters
    fn is_alpha(self) -> bool;
    /// Tests that self is an alphabetic character
    /// or a decimal digit
    fn is_alphanum(self) -> bool;
    /// Tests that self is a decimal digit
    fn is_dec_digit(self) -> bool;
    /// Tests that self is an hex digit
    fn is_hex_digit(self) -> bool;
    /// Tests that self is an octal digit
    fn is_oct_digit(self) -> bool;
    /// Tests that self is a binary digit
    fn is_bin_digit(self) -> bool;
    /// Gets the len in bytes for self
    fn len(self) -> usize;
    /// Tests that self is ASCII space or tab
    fn is_space(self) -> bool;
    /// Tests if byte is ASCII newline: \n
    fn is_newline(self) -> bool;
}
impl AsChar for u8 {
    #[inline]
    fn as_char(self) -> char {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_alpha(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_alphanum(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_dec_digit(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_hex_digit(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_oct_digit(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_bin_digit(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn len(self) -> usize {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_space(self) -> bool {
        panic!("STUB: not implemented");
    }
    fn is_newline(self) -> bool {
        panic!("STUB: not implemented");
    }
}
impl<'a> AsChar for &'a u8 {
    #[inline]
    fn as_char(self) -> char {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_alpha(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_alphanum(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_dec_digit(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_hex_digit(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_oct_digit(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_bin_digit(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn len(self) -> usize {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_space(self) -> bool {
        panic!("STUB: not implemented");
    }
    fn is_newline(self) -> bool {
        panic!("STUB: not implemented");
    }
}
impl AsChar for char {
    #[inline]
    fn as_char(self) -> char {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_alpha(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_alphanum(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_dec_digit(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_hex_digit(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_oct_digit(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_bin_digit(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn len(self) -> usize {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_space(self) -> bool {
        panic!("STUB: not implemented");
    }
    fn is_newline(self) -> bool {
        panic!("STUB: not implemented");
    }
}
impl<'a> AsChar for &'a char {
    #[inline]
    fn as_char(self) -> char {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_alpha(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_alphanum(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_dec_digit(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_hex_digit(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_oct_digit(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_bin_digit(self) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn len(self) -> usize {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_space(self) -> bool {
        panic!("STUB: not implemented");
    }
    fn is_newline(self) -> bool {
        panic!("STUB: not implemented");
    }
}
/// Indicates whether a comparison was successful, an error, or
/// if more data was needed
#[derive(Debug, Eq, PartialEq)]
pub enum CompareResult {
    /// Comparison was successful
    Ok,
    /// We need more data to be sure
    Incomplete,
    /// Comparison failed
    Error,
}
/// Abstracts comparison operations
pub trait Compare<T> {
    /// Compares self to another value for equality
    fn compare(&self, t: T) -> CompareResult;
    /// Compares self to another value for equality
    /// independently of the case.
    ///
    /// Warning: for `&str`, the comparison is done
    /// by lowercasing both strings and comparing
    /// the result. This is a temporary solution until
    /// a better one appears
    fn compare_no_case(&self, t: T) -> CompareResult;
}
fn lowercase_byte(c: u8) -> u8 {
    panic!("STUB: not implemented");
}
impl<'a, 'b> Compare<&'b [u8]> for &'a [u8] {
    #[inline(always)]
    fn compare(&self, t: &'b [u8]) -> CompareResult {
        panic!("STUB: not implemented");
    }
    #[inline(always)]
    fn compare_no_case(&self, t: &'b [u8]) -> CompareResult {
        panic!("STUB: not implemented");
    }
}
impl<'a, 'b> Compare<&'b str> for &'a [u8] {
    #[inline(always)]
    fn compare(&self, t: &'b str) -> CompareResult {
        panic!("STUB: not implemented");
    }
    #[inline(always)]
    fn compare_no_case(&self, t: &'b str) -> CompareResult {
        panic!("STUB: not implemented");
    }
}
impl<'a, 'b> Compare<&'b str> for &'a str {
    #[inline(always)]
    fn compare(&self, t: &'b str) -> CompareResult {
        panic!("STUB: not implemented");
    }
    #[inline(always)]
    fn compare_no_case(&self, t: &'b str) -> CompareResult {
        panic!("STUB: not implemented");
    }
}
impl<'a, 'b> Compare<&'b [u8]> for &'a str {
    #[inline(always)]
    fn compare(&self, t: &'b [u8]) -> CompareResult {
        panic!("STUB: not implemented");
    }
    #[inline(always)]
    fn compare_no_case(&self, t: &'b [u8]) -> CompareResult {
        panic!("STUB: not implemented");
    }
}
/// Look for a token in self
pub trait FindToken<T> {
    /// Returns true if self contains the token
    fn find_token(&self, token: T) -> bool;
}
impl<'a> FindToken<u8> for &'a [u8] {
    fn find_token(&self, token: u8) -> bool {
        panic!("STUB: not implemented");
    }
}
impl<'a> FindToken<u8> for &'a str {
    fn find_token(&self, token: u8) -> bool {
        panic!("STUB: not implemented");
    }
}
impl<'a, 'b> FindToken<&'a u8> for &'b [u8] {
    fn find_token(&self, token: &u8) -> bool {
        panic!("STUB: not implemented");
    }
}
impl<'a, 'b> FindToken<&'a u8> for &'b str {
    fn find_token(&self, token: &u8) -> bool {
        panic!("STUB: not implemented");
    }
}
impl<'a> FindToken<char> for &'a [u8] {
    fn find_token(&self, token: char) -> bool {
        panic!("STUB: not implemented");
    }
}
impl<'a> FindToken<char> for &'a str {
    fn find_token(&self, token: char) -> bool {
        panic!("STUB: not implemented");
    }
}
impl<'a> FindToken<char> for &'a [char] {
    fn find_token(&self, token: char) -> bool {
        panic!("STUB: not implemented");
    }
}
impl<'a, 'b> FindToken<&'a char> for &'b [char] {
    fn find_token(&self, token: &char) -> bool {
        panic!("STUB: not implemented");
    }
}
/// Look for a substring in self
pub trait FindSubstring<T> {
    /// Returns the byte position of the substring if it is found
    fn find_substring(&self, substr: T) -> Option<usize>;
}
impl<'a, 'b> FindSubstring<&'b [u8]> for &'a [u8] {
    fn find_substring(&self, substr: &'b [u8]) -> Option<usize> {
        panic!("STUB: not implemented");
    }
}
impl<'a, 'b> FindSubstring<&'b str> for &'a [u8] {
    fn find_substring(&self, substr: &'b str) -> Option<usize> {
        panic!("STUB: not implemented");
    }
}
impl<'a, 'b> FindSubstring<&'b str> for &'a str {
    fn find_substring(&self, substr: &'b str) -> Option<usize> {
        panic!("STUB: not implemented");
    }
}
/// Used to integrate `str`'s `parse()` method
pub trait ParseTo<R> {
    /// Succeeds if `parse()` succeeded. The byte slice implementation
    /// will first convert it to a `&str`, then apply the `parse()` function
    fn parse_to(&self) -> Option<R>;
}
impl<'a, R: FromStr> ParseTo<R> for &'a [u8] {
    fn parse_to(&self) -> Option<R> {
        panic!("STUB: not implemented");
    }
}
impl<'a, R: FromStr> ParseTo<R> for &'a str {
    fn parse_to(&self) -> Option<R> {
        panic!("STUB: not implemented");
    }
}
impl<'a, const N: usize> Compare<[u8; N]> for &'a [u8] {
    #[inline(always)]
    fn compare(&self, t: [u8; N]) -> CompareResult {
        panic!("STUB: not implemented");
    }
    #[inline(always)]
    fn compare_no_case(&self, t: [u8; N]) -> CompareResult {
        panic!("STUB: not implemented");
    }
}
impl<'a, 'b, const N: usize> Compare<&'b [u8; N]> for &'a [u8] {
    #[inline(always)]
    fn compare(&self, t: &'b [u8; N]) -> CompareResult {
        panic!("STUB: not implemented");
    }
    #[inline(always)]
    fn compare_no_case(&self, t: &'b [u8; N]) -> CompareResult {
        panic!("STUB: not implemented");
    }
}
impl<const N: usize> FindToken<u8> for [u8; N] {
    fn find_token(&self, token: u8) -> bool {
        panic!("STUB: not implemented");
    }
}
impl<'a, const N: usize> FindToken<&'a u8> for [u8; N] {
    fn find_token(&self, token: &u8) -> bool {
        panic!("STUB: not implemented");
    }
}
/// Abstracts something which can extend an `Extend`.
/// Used to build modified input slices in `escaped_transform`
pub trait ExtendInto {
    /// The current input type is a sequence of that `Item` type.
    ///
    /// Example: `u8` for `&[u8]` or `char` for `&str`
    type Item;
    /// The type that will be produced
    type Extender;
    /// Create a new `Extend` of the correct type
    fn new_builder(&self) -> Self::Extender;
    /// Accumulate the input into an accumulator
    fn extend_into(&self, acc: &mut Self::Extender);
}
#[cfg(feature = "alloc")]
impl ExtendInto for [u8] {
    type Item = u8;
    type Extender = Vec<u8>;
    #[inline]
    fn new_builder(&self) -> Vec<u8> {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn extend_into(&self, acc: &mut Vec<u8>) {
        panic!("STUB: not implemented");
    }
}
#[cfg(feature = "alloc")]
impl ExtendInto for &[u8] {
    type Item = u8;
    type Extender = Vec<u8>;
    #[inline]
    fn new_builder(&self) -> Vec<u8> {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn extend_into(&self, acc: &mut Vec<u8>) {
        panic!("STUB: not implemented");
    }
}
#[cfg(feature = "alloc")]
impl ExtendInto for str {
    type Item = char;
    type Extender = String;
    #[inline]
    fn new_builder(&self) -> String {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn extend_into(&self, acc: &mut String) {
        panic!("STUB: not implemented");
    }
}
#[cfg(feature = "alloc")]
impl ExtendInto for &str {
    type Item = char;
    type Extender = String;
    #[inline]
    fn new_builder(&self) -> String {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn extend_into(&self, acc: &mut String) {
        panic!("STUB: not implemented");
    }
}
#[cfg(feature = "alloc")]
impl ExtendInto for char {
    type Item = char;
    type Extender = String;
    #[inline]
    fn new_builder(&self) -> String {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn extend_into(&self, acc: &mut String) {
        panic!("STUB: not implemented");
    }
}
/// Helper trait to convert numbers to usize.
///
/// By default, usize implements `From<u8>` and `From<u16>` but not
/// `From<u32>` and `From<u64>` because that would be invalid on some
/// platforms. This trait implements the conversion for platforms
/// with 32 and 64 bits pointer platforms
pub trait ToUsize {
    /// converts self to usize
    fn to_usize(&self) -> usize;
}
impl ToUsize for u8 {
    #[inline]
    fn to_usize(&self) -> usize {
        panic!("STUB: not implemented");
    }
}
impl ToUsize for u16 {
    #[inline]
    fn to_usize(&self) -> usize {
        panic!("STUB: not implemented");
    }
}
impl ToUsize for usize {
    #[inline]
    fn to_usize(&self) -> usize {
        panic!("STUB: not implemented");
    }
}
#[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
impl ToUsize for u32 {
    #[inline]
    fn to_usize(&self) -> usize {
        panic!("STUB: not implemented");
    }
}
#[cfg(target_pointer_width = "64")]
impl ToUsize for u64 {
    #[inline]
    fn to_usize(&self) -> usize {
        panic!("STUB: not implemented");
    }
}
/// Equivalent From implementation to avoid orphan rules in bits parsers
pub trait ErrorConvert<E> {
    /// Transform to another error type
    fn convert(self) -> E;
}
impl<I> ErrorConvert<(I, ErrorKind)> for ((I, usize), ErrorKind) {
    fn convert(self) -> (I, ErrorKind) {
        panic!("STUB: not implemented");
    }
}
impl<I> ErrorConvert<((I, usize), ErrorKind)> for (I, ErrorKind) {
    fn convert(self) -> ((I, usize), ErrorKind) {
        panic!("STUB: not implemented");
    }
}
use crate::error;
impl<I> ErrorConvert<error::Error<I>> for error::Error<(I, usize)> {
    fn convert(self) -> error::Error<I> {
        panic!("STUB: not implemented");
    }
}
impl<I> ErrorConvert<error::Error<(I, usize)>> for error::Error<I> {
    fn convert(self) -> error::Error<(I, usize)> {
        panic!("STUB: not implemented");
    }
}
impl ErrorConvert<()> for () {
    fn convert(self) {
        panic!("STUB: not implemented");
    }
}
#[cfg(feature = "std")]
#[cfg_attr(feature = "docsrs", doc(cfg(feature = "std")))]
/// Helper trait to show a byte slice as a hex dump
pub trait HexDisplay {
    /// Converts the value of `self` to a hex dump, returning the owned
    /// `String`.
    fn to_hex(&self, chunk_size: usize) -> String;
    /// Converts the value of `self` to a hex dump beginning at `from` address, returning the owned
    /// `String`.
    fn to_hex_from(&self, chunk_size: usize, from: usize) -> String;
}
#[cfg(feature = "std")]
static CHARS: &[u8] = b"0123456789abcdef";
#[cfg(feature = "std")]
impl HexDisplay for [u8] {
    #[allow(unused_variables)]
    fn to_hex(&self, chunk_size: usize) -> String {
        panic!("STUB: not implemented");
    }
    #[allow(unused_variables)]
    fn to_hex_from(&self, chunk_size: usize, from: usize) -> String {
        panic!("STUB: not implemented");
    }
}
#[cfg(feature = "std")]
impl HexDisplay for str {
    #[allow(unused_variables)]
    fn to_hex(&self, chunk_size: usize) -> String {
        panic!("STUB: not implemented");
    }
    #[allow(unused_variables)]
    fn to_hex_from(&self, chunk_size: usize, from: usize) -> String {
        panic!("STUB: not implemented");
    }
}
/// A saturating iterator for usize.
pub struct SaturatingIterator {
    count: usize,
}
impl Iterator for SaturatingIterator {
    type Item = usize;
    fn next(&mut self) -> Option<Self::Item> {
        panic!("STUB: not implemented");
    }
}
/// Abstractions for range-like types.
pub trait NomRange<Idx> {
    /// The saturating iterator type.
    type Saturating: Iterator<Item = Idx>;
    /// The bounded iterator type.
    type Bounded: Iterator<Item = Idx>;
    /// `true` if `item` is contained in the range.
    fn contains(&self, item: &Idx) -> bool;
    /// Returns the bounds of this range.
    fn bounds(&self) -> (Bound<Idx>, Bound<Idx>);
    /// `true` if the range is inverted.
    fn is_inverted(&self) -> bool;
    /// Creates a saturating iterator.
    /// A saturating iterator counts the number of iterations starting from 0 up to the upper bound of this range.
    /// If the upper bound is infinite the iterator saturates at the largest representable value of its type and
    /// returns it for all further elements.
    fn saturating_iter(&self) -> Self::Saturating;
    /// Creates a bounded iterator.
    /// A bounded iterator counts the number of iterations starting from 0 up to the upper bound of this range.
    /// If the upper bounds is infinite the iterator counts up until the amount of iterations has reached the
    /// largest representable value of its type and then returns `None` for all further elements.
    fn bounded_iter(&self) -> Self::Bounded;
}
impl NomRange<usize> for Range<usize> {
    type Saturating = Range<usize>;
    type Bounded = Range<usize>;
    fn bounds(&self) -> (Bound<usize>, Bound<usize>) {
        panic!("STUB: not implemented");
    }
    fn contains(&self, item: &usize) -> bool {
        panic!("STUB: not implemented");
    }
    fn is_inverted(&self) -> bool {
        panic!("STUB: not implemented");
    }
    fn saturating_iter(&self) -> Self::Saturating {
        panic!("STUB: not implemented");
    }
    fn bounded_iter(&self) -> Self::Bounded {
        panic!("STUB: not implemented");
    }
}
impl NomRange<usize> for RangeInclusive<usize> {
    type Saturating = Range<usize>;
    type Bounded = Range<usize>;
    fn bounds(&self) -> (Bound<usize>, Bound<usize>) {
        panic!("STUB: not implemented");
    }
    fn contains(&self, item: &usize) -> bool {
        panic!("STUB: not implemented");
    }
    fn is_inverted(&self) -> bool {
        panic!("STUB: not implemented");
    }
    fn saturating_iter(&self) -> Self::Saturating {
        panic!("STUB: not implemented");
    }
    fn bounded_iter(&self) -> Self::Bounded {
        panic!("STUB: not implemented");
    }
}
impl NomRange<usize> for RangeFrom<usize> {
    type Saturating = SaturatingIterator;
    type Bounded = Range<usize>;
    fn bounds(&self) -> (Bound<usize>, Bound<usize>) {
        panic!("STUB: not implemented");
    }
    fn contains(&self, item: &usize) -> bool {
        panic!("STUB: not implemented");
    }
    fn is_inverted(&self) -> bool {
        panic!("STUB: not implemented");
    }
    fn saturating_iter(&self) -> Self::Saturating {
        panic!("STUB: not implemented");
    }
    fn bounded_iter(&self) -> Self::Bounded {
        panic!("STUB: not implemented");
    }
}
impl NomRange<usize> for RangeTo<usize> {
    type Saturating = Range<usize>;
    type Bounded = Range<usize>;
    fn bounds(&self) -> (Bound<usize>, Bound<usize>) {
        panic!("STUB: not implemented");
    }
    fn contains(&self, item: &usize) -> bool {
        panic!("STUB: not implemented");
    }
    fn is_inverted(&self) -> bool {
        panic!("STUB: not implemented");
    }
    fn saturating_iter(&self) -> Self::Saturating {
        panic!("STUB: not implemented");
    }
    fn bounded_iter(&self) -> Self::Bounded {
        panic!("STUB: not implemented");
    }
}
impl NomRange<usize> for RangeToInclusive<usize> {
    type Saturating = Range<usize>;
    type Bounded = Range<usize>;
    fn bounds(&self) -> (Bound<usize>, Bound<usize>) {
        panic!("STUB: not implemented");
    }
    fn contains(&self, item: &usize) -> bool {
        panic!("STUB: not implemented");
    }
    fn is_inverted(&self) -> bool {
        panic!("STUB: not implemented");
    }
    fn saturating_iter(&self) -> Self::Saturating {
        panic!("STUB: not implemented");
    }
    fn bounded_iter(&self) -> Self::Bounded {
        panic!("STUB: not implemented");
    }
}
impl NomRange<usize> for RangeFull {
    type Saturating = SaturatingIterator;
    type Bounded = Range<usize>;
    fn bounds(&self) -> (Bound<usize>, Bound<usize>) {
        panic!("STUB: not implemented");
    }
    fn contains(&self, item: &usize) -> bool {
        panic!("STUB: not implemented");
    }
    fn is_inverted(&self) -> bool {
        panic!("STUB: not implemented");
    }
    fn saturating_iter(&self) -> Self::Saturating {
        panic!("STUB: not implemented");
    }
    fn bounded_iter(&self) -> Self::Bounded {
        panic!("STUB: not implemented");
    }
}
impl NomRange<usize> for usize {
    type Saturating = Range<usize>;
    type Bounded = Range<usize>;
    fn bounds(&self) -> (Bound<usize>, Bound<usize>) {
        panic!("STUB: not implemented");
    }
    fn contains(&self, item: &usize) -> bool {
        panic!("STUB: not implemented");
    }
    fn is_inverted(&self) -> bool {
        panic!("STUB: not implemented");
    }
    fn saturating_iter(&self) -> Self::Saturating {
        panic!("STUB: not implemented");
    }
    fn bounded_iter(&self) -> Self::Bounded {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_offset_u8() {
        let s = b"abcd123";
        let a = &s[..];
        let b = &a[2..];
        let c = &a[..4];
        let d = &a[3..5];
        assert_eq!(a.offset(b), 2);
        assert_eq!(a.offset(c), 0);
        assert_eq!(a.offset(d), 3);
    }
    #[test]
    fn test_offset_str() {
        let a = "abcřèÂßÇd123";
        let b = &a[7..];
        let c = &a[..5];
        let d = &a[5..9];
        assert_eq!(a.offset(b), 7);
        assert_eq!(a.offset(c), 0);
        assert_eq!(a.offset(d), 5);
    }
    #[test]
    fn test_slice_index() {
        let a = "abcřèÂßÇd123";
        assert_eq!(a.slice_index(0), Ok(0));
        assert_eq!(a.slice_index(2), Ok(2));
    }
    #[test]
    fn test_slice_index_utf8() {
        let a = "a¡€💢€¡a";
        for (c, len) in a.chars().zip([1, 2, 3, 4, 3, 2, 1]) {
            assert_eq!(c.len(), len);
        }
        assert_eq!(a.slice_index(0), Ok(0));
        assert_eq!(a.slice_index(1), Ok(1));
        assert_eq!(a.slice_index(2), Ok(3));
        assert_eq!(a.slice_index(3), Ok(6));
        assert_eq!(a.slice_index(4), Ok(10));
        assert_eq!(a.slice_index(5), Ok(13));
        assert_eq!(a.slice_index(6), Ok(15));
        assert_eq!(a.slice_index(7), Ok(16));
        assert!(a.slice_index(8).is_err());
    }
}
