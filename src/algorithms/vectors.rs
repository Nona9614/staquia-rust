//! The arithmetic of plain digit vectors (`u64` per digit, the most significant first), used to spread
//! positions and to fit the noise. Unlike the other algorithms it is not a port: the JavaScript
//! `entities/staquia.ts` has the same functions.

/// `number += other`, both with the most significant digit first and `other` aligned to the right.
pub(crate) fn add(number: &mut [u64], other: &[u64], base: u64) {
    let mut carry = 0;
    let offset = number.len() - other.len();
    for i in (0..number.len()).rev() {
        let addend = if i >= offset { other[i - offset] } else { 0 };
        let digit = number[i] + addend + carry;
        number[i] = digit % base;
        carry = digit / base;
    }
}

/// `high - low` for `high >= low`, both of the same length.
pub(crate) fn substract(high: &[u64], low: &[u64], base: u64) -> Vec<u64> {
    let mut result = vec![0; high.len()];
    let mut borrow = 0;
    for i in (0..high.len()).rev() {
        let subtrahend = low[i] + borrow;
        if high[i] >= subtrahend {
            result[i] = high[i] - subtrahend;
            borrow = 0;
        } else {
            result[i] = high[i] + base - subtrahend;
            borrow = 1;
        }
    }
    result
}

/// `number / divisor`, rounded down.
pub(crate) fn divide(number: &[u64], divisor: u64, base: u64) -> Vec<u64> {
    let mut remainder = 0;
    number
        .iter()
        .map(|digit| {
            let value = remainder * base + digit;
            remainder = value % divisor;
            value / divisor
        })
        .collect()
}
