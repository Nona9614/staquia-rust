//! The characters of a system and their digits (JavaScript `aggregates/lexicon`).

use crate::structs::{NumberSystem, Signature};

/// The character of the middle digit, the one repeated by `start`.
pub(crate) fn middle(system: &NumberSystem) -> char {
    let signature = &system.signature;
    if signature.set.is_some() {
        // The middle digit of `1..=base - 1`, the same digit the range formula gives
        return signature.character(((system.base - 1) as u32).div_ceil(2) as u16);
    }
    let middle = (signature.last() as u32 + signature.first() as u32 - 1).div_ceil(2);
    // `first..=last` has no surrogates, so the middle is a character
    char::from_u32(middle).unwrap_or(signature.first())
}

/// The digit of a character, `None` if it is not a digit of the system.
pub(crate) fn code(system: &NumberSystem, ch: char) -> Option<u16> {
    let signature = &system.signature;
    if let Some(set) = signature.set {
        set_digit(set, ch)
    } else if ch == signature.zero() {
        Some(0)
    } else if (signature.first()..=signature.last()).contains(&ch) {
        Some((ch as u32 - signature.first() as u32 + 1) as u16)
    } else {
        None
    }
}

/// The character of a digit of the characters of a signature.
pub(crate) fn character(signature: &Signature, digit: u16) -> char {
    if let Some(set) = signature.set {
        set_character(set, digit).unwrap_or(char::REPLACEMENT_CHARACTER)
    } else if digit == 0 {
        signature.zero()
    } else {
        // Systems never include the surrogates, so every digit is a valid `char`
        char::from_u32(u32::from(signature.first()) + u32::from(digit) - 1)
            .unwrap_or(char::REPLACEMENT_CHARACTER)
    }
}

/// The character of a digit of a set, `None` past its end.
#[inline]
pub(crate) fn set_character(set: &str, digit: u16) -> Option<char> {
    let digit = usize::from(digit);
    if set.is_ascii() {
        set.as_bytes().get(digit).map(|byte| char::from(*byte))
    } else {
        set.chars().nth(digit)
    }
}

/// The digit of a character of a set, `None` if the set doesn't have it.
#[inline]
pub(crate) fn set_digit(set: &str, ch: char) -> Option<u16> {
    let index = if set.is_ascii() {
        // Sorted by their code, so a binary search finds them
        u8::try_from(ch)
            .ok()
            .and_then(|byte| set.as_bytes().binary_search(&byte).ok())
    } else {
        set.chars().position(|item| item == ch)
    }?;
    u16::try_from(index).ok()
}
