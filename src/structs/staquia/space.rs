//! Planning many positions at once: the spread between two positions and the room to stack them.

use super::Staquia;
use crate::Position;
use crate::errors::PositionError;
use crate::spacer;

impl Staquia {
    /// `count` positions spread evenly between `left` and `right`, at most 2 digits longer than `N` (and never
    /// reaching the threshold); `None` if they don't fit. Deterministic, the same positions as JavaScript's `spread`.
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::alphabet();
    /// let start = system.start()?;
    /// match system.spread(&start, &system.next(&start)?, 3) {
    ///     Some(positions) => assert_eq!(positions.len(), 3),
    ///     None => println!("no room: repair the list"),
    /// }
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn spread(&self, left: &Position, right: &Position, count: usize) -> Option<Vec<Position>> {
        spacer::spread(&self.system, left, right, count)
    }

    /// Whether `count` positions fit stacked from [`start`](Self::start), without creating them.
    ///
    /// # Errors
    ///
    /// The [`PositionError::EdgeReached`] the last [`next`](Self::next) would return when they don't fit.
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::alphabet();
    /// if let Err(error) = system.stack_room(1_000) {
    ///     println!("{error}");
    /// }
    /// ```
    pub fn stack_room(&self, count: usize) -> Result<(), PositionError> {
        spacer::stack_room(&self.system, count)
    }
}
