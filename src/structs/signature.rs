//! The signature of the system that created a position.

/// Identifies the meaning of the digits of a system: its characters and the fixed length of `N`.
/// Systems with the same signature create compatible positions.
///
/// The digits are the `zero` and either every character from `first` to `last` (a range), or the characters of
/// `set` (the zero followed by the digits, sorted by their code). A set that is a range is always stored as one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Signature {
    // The characters are up to `U+FFFF` (validated by `create`): kept as 2 bytes, positions stay small
    zero: u16,
    first: u16,
    last: u16,
    pub ln: u8,
    pub set: Option<&'static &'static str>,
}

/// A character of the Basic Multilingual Plane as its code.
#[inline]
fn code(ch: char) -> u16 {
    u16::try_from(u32::from(ch)).unwrap_or(u16::MAX)
}

/// A code back to its character.
#[inline]
fn character(code: u16) -> char {
    char::from_u32(u32::from(code)).unwrap_or(char::REPLACEMENT_CHARACTER)
}

impl Signature {
    /// The signature of a system: its characters must be up to `U+FFFF`.
    pub fn new(
        zero: char,
        first: char,
        last: char,
        ln: u8,
        set: Option<&'static &'static str>,
    ) -> Self {
        Self {
            zero: code(zero),
            first: code(first),
            last: code(last),
            ln,
            set,
        }
    }

    /// The character of the zero digit.
    #[inline]
    pub fn zero(&self) -> char {
        character(self.zero)
    }

    /// The character of the first digit.
    #[inline]
    pub fn first(&self) -> char {
        character(self.first)
    }

    /// The character of the last digit.
    #[inline]
    pub fn last(&self) -> char {
        character(self.last)
    }

    /// The character of a digit, from the `lexicon` aggregate.
    #[inline]
    pub fn character(&self, digit: u16) -> char {
        crate::lexicon::character(self, digit)
    }
}
