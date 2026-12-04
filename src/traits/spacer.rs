//! The public contract of planning many positions at once (JavaScript `ISpacer`, C# `ISpacer`).

use crate::Position;
use crate::errors::PositionError;

/// Plans the positions of many items at once. [`Staquia`](crate::Staquia) implements it.
///
/// ```
/// use staquia::{Spacer, Staquia};
///
/// let system = Staquia::alphabet();
/// let start = system.start()?;
/// let three = Spacer::spread(&system, &start, &system.next(&start)?, 3);
/// assert_eq!(three.map(|positions| positions.len()), Some(3));
/// assert!(Spacer::stack_room(&system, 10).is_ok());
/// # Ok::<(), staquia::Error>(())
/// ```
pub trait Spacer {
    /// `count` positions spread evenly between `left` and `right`, at most 2 digits longer than `N`; `None` if
    /// they don't fit. Deterministic.
    fn spread(&self, left: &Position, right: &Position, count: usize) -> Option<Vec<Position>>;

    /// Whether `count` positions fit stacked from [`start`](crate::Forger::start), without creating them.
    ///
    /// # Errors
    ///
    /// The [`PositionError::EdgeReached`] the last `next` would return when they don't fit.
    fn stack_room(&self, count: usize) -> Result<(), PositionError>;
}
