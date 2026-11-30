//! `left + right`.

use crate::structs::Digits;

/// `left + right` of two integers. The result keeps the length of the longest one (its leading zeroes too), and
/// grows one digit only when the sum carries beyond it.
pub(crate) fn add(base: i32, left: &Digits, right: &Digits) -> Digits {
    let mut sum = Digits::new();
    let upper = left.upper.max(right.upper);
    let mut carry = 0;
    for n in 0..=upper {
        let digit = left.get(n) + right.get(n) + carry;
        carry = i32::from(digit >= base);
        sum.set(n, digit - carry * base);
    }
    sum.upper = upper;
    if carry != 0 {
        sum.upper += 1;
        sum.set(sum.upper, carry);
    }
    sum
}
