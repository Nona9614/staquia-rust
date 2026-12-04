//! The number system that creates the positions.

mod create;
mod forge;
mod noise;
mod options;
mod presets;
mod properties;
mod space;
mod traits;
mod verify;

pub use options::Options;

use crate::structs::NumberSystem;

/// A lexicographic number system that creates **positions**: short strings that keep the order of a list.
///
/// Sort the items by their position string and you get the order back; moving an item only changes its own
/// position. Create one with [`Staquia::create`] (or [`Staquia::default`]), then use it to create
/// [`Position`](crate::Position)s, or give it to a [`LexicalList`](crate::LexicalList) to keep the positions of your values
/// in sync. Nothing panics: every function that can fail returns a [`Result`].
///
/// A system is a small [`Copy`] value, it never allocates.
///
/// # Example
///
/// ```
/// use staquia::Staquia;
///
/// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
///
/// let start = system.start()?; // "mmmmm!"
/// let next = system.next(&start)?; // "mmmmn!", stacked after start
/// let core = system.core(&start, &next)?; // "mmmmmn", between both
///
/// assert_eq!(core.to_string(), "mmmmmn");
/// assert!(start < core && core < next);
/// # Ok::<(), staquia::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Staquia {
    /// The data of the system: its characters, lengths and noise.
    system: NumberSystem,
}

impl Default for Staquia {
    /// The default system, ready for production, see [`Options::default`]: low noise, so two clients moving an item
    /// into the same gap at the same time get different positions.
    ///
    /// ```
    /// use staquia::{Noise, Staquia};
    ///
    /// let system = Staquia::default();
    /// assert_eq!(system.noise(), Noise::Low);
    /// let start = system.start()?;
    /// assert!(start.to_string().starts_with("ʰʰʰʰʰ")); // and one random digit
    /// assert_eq!(start.len(), 6);
    /// # Ok::<(), staquia::Error>(())
    /// ```
    fn default() -> Self {
        match Self::create_with_options(Options::default()) {
            Ok(system) => system,
            Err(_) => unreachable!("the default options are valid"),
        }
    }
}
