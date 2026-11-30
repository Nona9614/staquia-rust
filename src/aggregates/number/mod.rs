//! The functions of the numbers of the algorithms (JavaScript `aggregates/number`): changing their length and
//! comparing them. [`Digits`](crate::structs::Digits) mounts them as its methods.

mod compare;
mod shape;

pub(crate) use compare::compare;
pub(crate) use shape::{compact, expand, extend, is_zero, length, pop, shrink, stack};

#[cfg(test)]
mod tests;
