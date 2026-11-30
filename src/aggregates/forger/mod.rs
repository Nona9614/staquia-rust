//! The functions that create positions (JavaScript `aggregates/forger`): the ones of the
//! [`Deterministic`](crate::structs::Deterministic) forger, also used by the [`Noisy`](crate::structs::Noisy) one
//! before it adds the random digits.

use core::cmp::Ordering;

use crate::Position;
use crate::algorithms;
use crate::composer::raw;
use crate::errors::{Direction, PositionError};
use crate::lexicon;
use crate::structs::{Digits, NumberSystem};

/// The `N` section of a position as a number.
fn n(position: &Position) -> Digits {
    Digits::from_slice(position.n())
}

/// A position of the system with this measured length: an overflow above `lmax`, a threshold warning from `lϰ`
/// (JavaScript `results/position-result`).
pub(crate) fn result(
    system: &NumberSystem,
    length: usize,
    position: impl FnOnce() -> Position,
) -> Result<Position, PositionError> {
    let position = position().measured_as(length);
    if length > system.lmax {
        return Err(PositionError::Overflow {
            position: position.truncated(system.lmax + 1),
            length,
            limit: system.lmax,
        });
    }
    if length >= system.lthreshold {
        return Err(PositionError::ThresholdReached {
            position,
            length,
            threshold: system.lthreshold,
        });
    }
    Ok(position)
}

/// Positions of another system have different digits (JavaScript `isForeign`).
pub(crate) fn verify(system: &NumberSystem, position: &Position) -> Result<(), PositionError> {
    if *position.signature() == system.signature {
        Ok(())
    } else {
        Err(PositionError::SystemMismatch {
            position: *position,
        })
    }
}

/// Creates a position from a number of the algorithms (JavaScript `from`).
pub(crate) fn compose(system: &NumberSystem, number: &Digits) -> Result<Position, PositionError> {
    let length = (number.upper - number.lower + 1).max(0) as usize;
    let ln = system.ln() as i32;
    let mut n = Digits::new();
    n.upper = ln - 1;
    let mut z = Digits::new();
    if length > ln as usize {
        let offset = number.upper - n.upper;
        for i in (0..ln).rev() {
            n.set(i, number.get(i + offset));
        }
        let remaining = offset - number.lower;
        z.upper = remaining - 1;
        for k in 0..remaining {
            z.set(remaining - 1 - k, number.get(offset - 1 - k));
        }
    } else if length == ln as usize {
        for i in (number.lower..=number.upper).rev() {
            n.set(i, number.get(i));
        }
    } else {
        let offset = ln - length as i32;
        for i in (offset..ln).rev() {
            n.set(i, number.get(i - offset));
        }
    }
    result(system, length, || {
        Position::new(
            system.signature,
            (0..ln).rev().map(|i| n.get(i) as u16),
            (0..=z.upper).rev().map(|i| z.get(i) as u16),
        )
    })
}

/// Creates a position from its digits (`N` followed by `Z`, the most significant first).
pub(crate) fn from_digits(
    system: &NumberSystem,
    digits: &[u16],
) -> Result<Position, PositionError> {
    if let Some(index) = digits.iter().position(|d| i32::from(*d) >= system.base) {
        let character = system.signature.character(digits[index]);
        return Err(PositionError::InvalidCharacter { character, index });
    }
    if digits.len() > system.lmax {
        let (n, z) = digits.split_at(system.ln());
        let position = Position::new(system.signature, n.iter().copied(), z.iter().copied())
            .measured_as(digits.len());
        return Err(PositionError::Overflow {
            position: position.truncated(system.lmax + 1),
            length: digits.len(),
            limit: system.lmax,
        });
    }
    compose(system, &Digits::from_slice(digits))
}

/// Creates a position from its string.
pub(crate) fn forge(system: &NumberSystem, string: &str) -> Result<Position, PositionError> {
    let mut length = 0usize;
    for (index, character) in string.chars().enumerate() {
        if lexicon::code(system, character).is_none() {
            return Err(PositionError::InvalidCharacter { character, index });
        }
        length = index + 1;
    }
    let ln = system.ln();
    let codes = || {
        string
            .chars()
            .map(|ch| lexicon::code(system, ch).unwrap_or(0))
    };
    result(system, length, || {
        if length > ln {
            Position::new(system.signature, codes().take(ln), codes().skip(ln))
        } else {
            // `N` is completed with zeroes to the right, `Z` is a single zero
            Position::new(
                system.signature,
                codes().chain(core::iter::repeat(0)).take(ln),
                core::iter::once(0),
            )
        }
    })
}

/// The first position of a list: the middle digit repeated in the whole `N`.
pub(crate) fn start(system: &NumberSystem) -> Result<Position, PositionError> {
    let middle = lexicon::code(system, lexicon::middle(system)).unwrap_or(0);
    result(system, system.ln(), || {
        Position::new(
            system.signature,
            core::iter::repeat_n(middle, system.ln()),
            core::iter::once(0),
        )
    })
}

/// The position right after another: `N + 1`.
pub(crate) fn next(system: &NumberSystem, reference: &Position) -> Result<Position, PositionError> {
    verify(system, reference)?;
    // `n` has a fixed size, so its leading zeroes must be kept (no trim)
    let after = algorithms::after(system.base, &n(reference), false);
    // A carry beyond the fixed `n` size means `n` was already the last value
    if after.upper >= system.ln() as i32 {
        return Err(PositionError::EdgeReached {
            position: *reference,
            direction: Direction::Next,
        });
    }
    compose(system, &after)
}

/// The position right before another: `N - 1`.
pub(crate) fn previous(
    system: &NumberSystem,
    reference: &Position,
) -> Result<Position, PositionError> {
    verify(system, reference)?;
    if reference.n().iter().all(|digit| *digit == 0) {
        return Err(PositionError::EdgeReached {
            position: *reference,
            direction: Direction::Previous,
        });
    }
    let before = algorithms::before(system.base, &n(reference), false);
    compose(system, &before)
}

/// A position between two others, in either order: the room of `N` first, then `Z`.
pub(crate) fn core(
    system: &NumberSystem,
    previous: &Position,
    next: &Position,
) -> Result<Position, PositionError> {
    verify(system, previous)?;
    verify(system, next)?;
    let (previous, next) = if previous.cmp(next) == Ordering::Greater {
        (next, previous)
    } else {
        (previous, next)
    };
    // Not enough room in `N` (a difference below 2): use the `Z` section
    let (difference, _) = algorithms::substract(system.base, &n(previous), &n(next));
    let number = if difference.upper == 0 && difference.get(0) < 2 {
        algorithms::diverge(system.base, &raw(previous), &raw(next))
    } else {
        algorithms::between(system.base, &n(previous), &n(next), true)
    };
    compose(system, &number)
}

#[cfg(test)]
mod tests;
