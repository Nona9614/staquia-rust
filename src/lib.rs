#![doc(
    html_logo_url = "https://nona9614.github.io/staquia/brand/staquia.svg",
    html_favicon_url = "https://nona9614.github.io/staquia/brand/staquia.svg"
)]
//! Staquia creates **positions**: short strings that keep the order of a list.
//!
//! Sort the items by their position string and you get the order back; moving an item only changes its own
//! position, so only one row is written to the database per change. It is the Rust version of the
//! [staquia](https://github.com/Nona9614/staquia-js) JavaScript library (also available for
//! [Python](https://github.com/Nona9614/staquia-python)): for the same system and operations, all of them create the same
//! positions.
//!
//! The guides (how positions work, storing them in a database, error handling) are on the
//! [documentation site](https://nona9614.github.io/staquia/#view=get-started&lang=rust), which opens with every example in
//! Rust.
//!
//! - [`Staquia`] is a number system that creates [`Position`]s.
//! - [`LexicalList`] keeps the order of your values and their positions in sync.
//!
//! Nothing panics: every operation that can fail returns a [`Result`] with an error enum
//! ([`PositionError`], [`LexicalError`]) that works with `?`.
//!
//! # Example
//!
//! ```
//! use staquia::Staquia;
//!
//! let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
//!
//! let first = system.start()?; // "mmmmm!"
//! let second = system.next(&first)?; // "mmmmn!"
//! let between = system.core(&first, &second)?; // "mmmmmn"
//!
//! let mut positions = [second.to_string(), first.to_string(), between.to_string()];
//! positions.sort();
//! assert_eq!(positions, ["mmmmm!", "mmmmmn", "mmmmn!"]);
//! # Ok::<(), staquia::Error>(())
//! ```
#![forbid(unsafe_code)]
#![warn(missing_docs)]
// `Rejected` gives the values back on failure instead of boxing them
#![allow(clippy::result_large_err)]

mod aggregates;
mod enums;
mod errors;
mod lists;
mod macros;
mod structs;
#[cfg(test)]
mod test_support;
mod traits;

pub use aggregates::noise::noise_seed;
pub use enums::Noise;
pub use errors::{CreateError, Direction, Error, LexicalError, PositionError, Rejected};
pub use lists::{DEFAULT_REACH, Item, Iter, LexicalItem, LexicalList, Replaced};
#[doc(hidden)]
pub use macros::__private;
pub use structs::{Options, Position, Staquia};
pub use traits::{ConfigurableNoise, Forger, OverflowVerifier, Spacer};

// The aggregates at the root of the crate, so the code says `crate::forger::start`
use aggregates::{algorithms, composer, forger, lexicon, noise, number, spacer, verifier};

/// The maximum length of a position (`ln + lz`) of any system.
///
/// Positions live on the stack in an array of this size, so they never allocate.
pub const MAX_LENGTH: usize = 32;

/// Runs the examples of the README as doc tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
