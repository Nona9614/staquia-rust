//! The port of the JavaScript `tests/specs/integration-tests/staquia/` (35 tests): the public API of
//! `Staquia`. The tests keep the names of the JavaScript methods.
//!
//! The library contract is that positions sorted as plain strings keep the same order as the list, so every
//! generated position must respect the string order and the `Ord` of `Position`.

mod core;
mod forge;
mod stacking;
mod systems;

use staquia::{Position, PositionError, Staquia};

/// ln = 4, lz = 12 → lmax = 16, fϰ = 0.15 → lϰ = 14.
fn system() -> Staquia {
    Staquia::create('!', 'a', 'z', 4, 12, 0.15).expect("valid system")
}

fn forge(string: &str) -> Position {
    system().forge(string).expect("valid position")
}

/// `left` is strictly before `right` both as strings (what a database sorts) and as positions.
fn assert_before(left: &Position, right: &Position) {
    let (l, r) = (left.to_string(), right.to_string());
    assert!(l < r, "The position string '{l}' must sort before '{r}'.");
    assert!(
        left < right,
        "The position '{l}' must compare as less than '{r}'."
    );
    assert!(
        right > left,
        "The position '{r}' must compare as greater than '{l}'."
    );
}

/// The result failed with an overflow.
fn assert_overflow(result: Result<Position, PositionError>, label: &str) {
    match result {
        Ok(position) => panic!("{label} must fail with an overflow but returned '{position}'."),
        Err(error) => assert!(
            error.is_overflow(),
            "{label} must fail with an overflow but got '{error}'."
        ),
    }
}

/// The result failed because of a position from another system.
fn assert_mismatch(result: Result<Position, PositionError>, label: &str) {
    match result {
        Ok(position) => {
            panic!("{label} must fail with a system mismatch but returned '{position}'.")
        }
        Err(error) => assert!(
            error.is_mismatch(),
            "{label} must fail with a system mismatch but got '{error}'."
        ),
    }
}

/// The result failed because of a character that is not a digit.
fn assert_invalid(string: &str, index: usize) {
    match system().forge(string) {
        Ok(position) => panic!("forge('{string}') must fail but returned '{position}'."),
        Err(PositionError::InvalidCharacter { index: actual, .. }) => {
            assert_eq!(
                actual, index,
                "forge('{string}') must fail at the index {index}."
            );
        }
        Err(error) => {
            panic!("forge('{string}') must fail with an invalid character but got '{error}'.")
        }
    }
}

/// The system positions use only its characters and round-trip through `forge`.
fn assert_system(system: &Staquia, characters: &str, label: &str) {
    let start = system.start().unwrap();
    let next = system.next(&start).unwrap();
    for position in [start, next, system.core(&start, &next).unwrap()] {
        let string = position.to_string();
        assert!(
            string.chars().all(|ch| characters.contains(ch)),
            "{label}: the position '{string}' uses characters from another system."
        );
        let forged = system.forge(&string).unwrap();
        assert_eq!(
            forged.to_string(),
            string,
            "{label}: '{string}' does not round-trip."
        );
        assert_eq!(forged, position, "{label}: '{string}' does not round-trip.");
    }
}

/// Narrows the gap between two adjacent positions from one side until the threshold.
fn narrow_until_threshold(from_left: bool) {
    let system = system();
    let mut left = system.start().unwrap();
    let mut right = system.next(&left).unwrap();
    for i in 0..500 {
        match system.core(&left, &right) {
            Ok(core) => {
                assert_before(&left, &core);
                assert_before(&core, &right);
                if from_left { left = core } else { right = core }
            }
            Err(error) => {
                assert!(
                    error.is_dangerous() || error.is_overflow(),
                    "The narrowing must stop at the threshold, got '{error}'."
                );
                assert!(
                    i > 0,
                    "The system must allow at least one insertion between adjacent positions."
                );
                return;
            }
        }
    }
    panic!("The gap was narrowed 500 times without reaching the threshold.");
}

const ALPHABET: &str = "!abcdefghijklmnopqrstuvwxyz";
const DIGITS: &str = "#0123456789";
