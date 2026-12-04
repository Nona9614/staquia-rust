//! The public contract of checking the length of a position (JavaScript `IOverflowVerifier`, C#
//! `IOverflowVerifier`).

use crate::Position;

/// Checks the length of a position against the limits of its system. [`Staquia`](crate::Staquia) implements it.
///
/// ```
/// use staquia::{OverflowVerifier, Staquia};
///
/// let system = Staquia::alphabet();
/// let start = system.start()?;
/// assert!(!OverflowVerifier::has_overflow(&system, &start));
/// assert!(!OverflowVerifier::is_threshold_reached(&system, &start));
/// # Ok::<(), staquia::Error>(())
/// ```
pub trait OverflowVerifier {
    /// Whether the position is longer than the maximum length of the system.
    fn has_overflow(&self, position: &Position) -> bool;

    /// Whether the position reached the threshold: valid, but the list should be spaced again soon.
    fn is_threshold_reached(&self, position: &Position) -> bool;
}
