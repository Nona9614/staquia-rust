//! The functions of a number system, grouped by what they do (JavaScript `aggregates`): each module works on a
//! [`NumberSystem`](crate::structs::NumberSystem) (or on plain digits, like the algorithms) and keeps no state, except
//! the random source of the noise.

pub(crate) mod algorithms;
pub(crate) mod composer;
pub(crate) mod forger;
pub(crate) mod lexicon;
pub(crate) mod noise;
pub(crate) mod number;
pub(crate) mod spacer;
pub(crate) mod verifier;
