//! The functions that change the length of a number (JavaScript `aggregates/number`).

use crate::structs::Digits;

/// Removes the most significant digit.
pub(crate) fn pop(number: &mut Digits) {
    number.remove(number.upper);
    number.upper -= 1;
}

/// Removes the zeroes at the left; a number of only zeroes becomes the single digit `0`.
pub(crate) fn compact(number: &mut Digits) {
    let mut upper = number.upper;
    let mut n = number.upper;
    while n >= number.lower {
        if number.get(n) == 0 {
            number.remove(n);
            upper -= 1;
        } else {
            break;
        }
        n -= 1;
    }
    if upper < 0 {
        number.lower = 0;
        upper = 0;
        number.set(0, 0);
    }
    number.upper = upper;
}

/// Adds `size` zeroes at the left.
pub(crate) fn expand(number: &mut Digits, size: i32) {
    let upper = number.upper;
    number.upper = upper + size;
    for i in upper + 1..size + upper + 1 {
        number.set(i, 0);
    }
}

/// Shifts the digits from the index `0` by `size` and fills the gap with zeroes.
pub(crate) fn extend(number: &mut Digits, size: i32) {
    let upper = number.upper;
    number.upper = size + upper;
    let mut n = upper;
    while n >= 0 {
        number.set(n + size, number.get(n));
        n -= 1;
    }
    for n in 0..size {
        number.set(n, 0);
    }
}

/// Writes the digits of `other` at the left of this number.
pub(crate) fn stack(number: &mut Digits, other: &Digits) {
    let mut upper = number.upper;
    for i in other.lower..=other.upper {
        upper += 1;
        number.set(upper, other.get(i));
    }
    number.upper = upper;
}

/// Removes the `size` least significant digits, the opposite of [`extend`]: the number divided by `base^size`,
/// rounded down.
pub(crate) fn shrink(number: &mut Digits, size: i32) {
    if size <= 0 {
        return;
    }
    let upper = number.upper;
    for n in number.lower..=upper - size {
        number.set(n, number.get(n + size));
    }
    for n in (upper - size + 1).max(number.lower)..=upper {
        number.remove(n);
    }
    number.upper = (upper - size).max(number.lower);
}

/// The number of digits between both bounds, `0` for an empty number (`upper < lower`).
pub(crate) fn length(number: &Digits) -> usize {
    (number.upper - number.lower + 1).max(0) as usize
}

/// Whether the number is the single digit zero.
pub(crate) fn is_zero(number: &Digits) -> bool {
    number.upper == 0 && number.lower == 0 && number.get(0) == 0
}
