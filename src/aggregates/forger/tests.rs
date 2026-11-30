//! The port of the JavaScript `tests/specs/integration-tests/composer.test.ts` (4 tests) and
//! `tests/specs/integration-tests/forger.test.ts` (9 tests), which test the internal functions.

use super::{compose, forge};
use crate::Position;
use crate::composer::raw;
use crate::errors::PositionError;
use crate::structs::Digits;
use crate::structs::NumberSystem;
use crate::test_support::{alpha, letter, text};

/// The JavaScript `AlphabeticalSystem` mock: ln = 4, lz = 12, lmax = 16, lϰ = 14.
fn system() -> NumberSystem {
    NumberSystem::new()
        .use_characters('!', 'a', 'z')
        .and_then(|system| system.use_lengths(4, 12, 0.15))
        .expect("valid system")
}

/// The letters of digits, the most significant first.
fn letters(digits: &[u16]) -> String {
    digits
        .iter()
        .map(|digit| letter(i32::from(*digit)))
        .collect()
}

/// A position built from its sections, without the checks of a system (JavaScript `new Position()`).
fn position(n: &str, z: &str) -> Position {
    let digits = |s: &str| {
        s.chars()
            .map(|ch| if ch == '!' { 0 } else { ch as u16 - 96 })
            .collect::<Vec<_>>()
    };
    Position::new(
        system().signature,
        digits(n).into_iter(),
        digits(z).into_iter(),
    )
}

/// Asserts the sections of a position.
fn assert_sections(position: &Position, n: &str, z: &str) {
    assert_eq!(position.n().len(), 4, "n.upperBound");
    assert_eq!(letters(position.n()), n, "position.n");
    assert_eq!(position.z().len(), z.len(), "z.upperBound");
    assert_eq!(letters(position.z()), z, "position.z");
}

/// The characters of a number with the system characters (JavaScript `reduce`).
fn reduce(system: &NumberSystem, number: &Digits) -> String {
    (number.lower..=number.upper)
        .rev()
        .map(|i| system.signature.character(number.get(i) as u16))
        .collect()
}

// Composer

/// Should transform the digits to their string values.
#[test]
fn reduce_short_digits() {
    let reduced = reduce(&system(), &alpha("ldix"));
    assert_eq!(reduced.chars().count(), 4, "length");
    assert_eq!(reduced, "ldix", "string");
}

/// Should transform the long digits to their string values.
#[test]
fn reduce_long_digits() {
    let reduced = reduce(&system(), &alpha("ldixjvep"));
    assert_eq!(reduced.chars().count(), 8, "length");
    assert_eq!(reduced, "ldixjvep", "string");
}

/// Should transorm a position to a number.
#[test]
fn raw_position_to_number() {
    let number = raw(&position("ozvx", "!klwqrbvdjeyh"));
    assert_eq!((number.lower, number.upper), (0, 16));
    assert_eq!(text(&number), "ozvx!klwqrbvdjeyh");
}

/// Should transorm a position to a number and extend it with zeroes. The Rust `raw` always uses the
/// position's own length (the only one the library uses), so the zeroes are added with `extend`.
#[test]
fn raw_position_to_number_extended() {
    let mut number = raw(&position("ozvx", "!klwqrbvdjeyh"));
    number.extend(4);
    assert_eq!((number.lower, number.upper), (0, 20));
    assert_eq!(text(&number), "ozvx!klwqrbvdjeyh!!!!");
}

// Forger

/// Should forge a position from a string smaller than ln.
#[test]
fn forge_from_small_string() {
    assert_sections(&forge(&system(), "nux").unwrap(), "nux!", "!");
}

/// Should forge a position from a string bigger than ln.
#[test]
fn forge_from_bigger_string() {
    assert_sections(&forge(&system(), "kofeqc").unwrap(), "kofe", "qc");
}

/// Should forge a position from a string with length ln.
#[test]
fn forge_n_length_string() {
    assert_sections(&forge(&system(), "rjld").unwrap(), "rjld", "!");
}

/// Should transform a number shorter than N length.
#[test]
fn from_shorter_than_n_number() {
    assert_sections(&compose(&system(), &alpha("ozv")).unwrap(), "ozv!", "!");
}

/// Should transform a number equal to N length.
#[test]
fn from_equal_to_n_number() {
    assert_sections(&compose(&system(), &alpha("ozvx")).unwrap(), "ozvx", "!");
}

/// Should transform a number bigger than N length.
#[test]
fn from_bigger_than_n_number() {
    assert_sections(
        &compose(&system(), &alpha("ozvxklwqr")).unwrap(),
        "ozvx",
        "klwqr",
    );
}

/// Should mark the number as a threshold reached warning.
#[test]
fn from_dangerous_number() {
    let error = compose(&system(), &alpha("ozvx!klwqrbvdj")).unwrap_err();
    let PositionError::ThresholdReached {
        position,
        length,
        threshold,
    } = error
    else {
        panic!("{error}")
    };
    assert_eq!((length, threshold), (14, 14));
    assert_sections(&position, "ozvx", "!klwqrbvdj");
}

/// Should mark the number as an overflow, with the position that caused it.
#[test]
fn from_overflowed_number() {
    let error = compose(&system(), &alpha("ozvx!klwqrbvdjeyh")).unwrap_err();
    let PositionError::Overflow {
        position,
        length,
        limit,
    } = error
    else {
        panic!("{error}")
    };
    assert_eq!((length, limit), (17, 16));
    assert_sections(&position, "ozvx", "!klwqrbvdjeyh");
}

/// Should parse a number with lower bound.
#[test]
fn from_number_with_lower_bound() {
    let mut number = Digits::new();
    for (index, digit) in [(3, 1), (2, 2), (1, 3), (0, 4), (-1, 5), (-2, 6)] {
        number.set(index, digit);
    }
    number.upper = 3;
    number.lower = -2;
    assert_sections(&compose(&system(), &number).unwrap(), "abcd", "ef");
}
