//! The conversions between positions and the numbers of the algorithms (JavaScript `aggregates/composer`).

use crate::Position;
use crate::structs::Digits;

/// Every digit of a position as a number (JavaScript `raw`, with the position's own length).
pub(crate) fn raw(position: &Position) -> Digits {
    Digits::from_slice(position.digits())
}

/// A position (`N` followed by `Z`) as an integer of `width` digits, rounded down: completed with zeroes when it is
/// shorter, and without the digits after `width` when it is longer (JavaScript `floor`).
pub(crate) fn floor(position: &Position, width: usize) -> Digits {
    let length = position.digits().len();
    let mut number = raw(position);
    if width >= length {
        number.extend((width - length) as i32);
    } else {
        number.shrink((length - width) as i32);
    }
    number
}

/// A position as an integer of `width` digits, rounded up: its [`floor`], plus one when a digit after `width` is
/// not a zero (JavaScript `ceil`).
pub(crate) fn ceil(base: i32, position: &Position, width: usize) -> Digits {
    let number = floor(position, width);
    let length = position.digits().len();
    if width >= length {
        return number;
    }
    // The floor scaled back to the whole position: equal when every dropped digit is a zero
    let mut scaled = number.duplicate();
    scaled.extend((length - width) as i32);
    if scaled.compare(&raw(position)) == core::cmp::Ordering::Equal {
        number
    } else {
        crate::algorithms::after(base, &number, false)
    }
}
