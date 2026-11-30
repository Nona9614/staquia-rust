//! `number / divisor`.

use crate::structs::Digits;

/// `number / divisor` of an integer by a positive integer, rounded down and without leading zeroes.
pub(crate) fn divide(base: i32, number: &Digits, divisor: u64) -> Digits {
    let mut quotient = Digits::new();
    quotient.upper = number.upper;
    let mut remainder: u64 = 0;
    let mut n = number.upper;
    while n >= 0 {
        let value = remainder * base as u64 + number.get(n) as u64;
        remainder = value % divisor;
        quotient.set(n, (value / divisor) as i32);
        n -= 1;
    }
    quotient.compact();
    quotient
}
