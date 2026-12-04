//! Creating positions: from digits or strings, stacked, and between two others.

use super::Staquia;
use crate::Position;
use crate::errors::PositionError;
use crate::forger;
use crate::lexicon;
use crate::traits::SystemForger;

impl Staquia {
    /// Creates a position from its digits (`N` followed by `Z`, the most significant first), the inverse
    /// of [`Position::digits`]. `N` takes the `ln` most significant digits.
    ///
    /// # Example
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// let start = system.start()?;
    ///
    /// // Rebuilds the same position from its digits
    /// let copy = system.from_digits(start.digits())?;
    /// assert_eq!(copy.to_string(), "mmmmm!");
    /// # Ok::<(), staquia::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`PositionError::Overflow`] if the position is too long, [`PositionError::ThresholdReached`] if it
    /// reached the threshold. A digit bigger than the last digit of the system is reported as an
    /// [`PositionError::InvalidCharacter`] with the character it would have.
    pub fn from_digits(&self, digits: &[u16]) -> Result<Position, PositionError> {
        forger::from_digits(&self.system, digits)
    }

    /// Creates a position from its string, for example one stored in a database.
    ///
    /// When the string is shorter than the `N` section (`ln` characters), `N` is completed with zeroes
    /// **to the right**, which keeps the string order (`"xy"` becomes `"xy!!!!"`).
    ///
    /// # Example
    ///
    /// ```
    /// use staquia::{PositionError, Staquia};
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    ///
    /// assert_eq!(system.forge("xy")?.to_string(), "xy!!!!");
    ///
    /// // Every character must be a digit of the system: the zero or a character from first to last
    /// let invalid = system.forge("abC");
    /// assert!(matches!(invalid, Err(PositionError::InvalidCharacter { character: 'C', index: 2 })));
    /// # Ok::<(), staquia::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`PositionError::InvalidCharacter`] for a character that is not a digit of the system,
    /// [`PositionError::Overflow`] if it is too long, [`PositionError::ThresholdReached`] if it reached the
    /// threshold.
    pub fn forge(&self, string: &str) -> Result<Position, PositionError> {
        forger::forge(&self.system, string)
    }

    /// Creates the recommended first position of a list: the middle digit repeated in the whole `N`
    /// section, so there is the same room to stack items before and after it.
    ///
    /// With a [`Noise`](crate::Noise) other than `Off` the position ends with that many random digits, so two
    /// clients creating a position in the same place at the same time get different strings (see
    /// [`Options::noise`](crate::Options::noise)).
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// // The middle digit of "a" to "z" (with the zero "!") is "m"
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert_eq!(system.start()?.to_string(), "mmmmm!");
    /// # Ok::<(), staquia::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`PositionError::CollisionRisk`] when the random digits don't fit whole (the position is in the error),
    /// and also:
    ///
    /// [`PositionError::ThresholdReached`] when `ln` alone reaches the threshold of the system.
    pub fn start(&self) -> Result<Position, PositionError> {
        self.system.forger.start(&self.system)
    }

    /// Creates the position right after another, to stack an item at the end of a list.
    ///
    /// It adds `1` to the `N` section, so the position never gets longer (its `Z` section is dropped).
    ///
    /// With a [`Noise`](crate::Noise) other than `Off` the position ends with that many random digits, so two
    /// clients creating a position in the same place at the same time get different strings (see
    /// [`Options::noise`](crate::Options::noise)).
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    ///
    /// let next = system.next(&system.start()?)?;
    /// assert_eq!(next.to_string(), "mmmmn!");
    /// # Ok::<(), staquia::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`PositionError::CollisionRisk`] when the random digits don't fit whole (the position is in the error),
    /// and also:
    ///
    /// [`PositionError::EdgeReached`] when `N` is already the last value (every digit is `last`),
    /// [`PositionError::SystemMismatch`] if the position belongs to another system.
    pub fn next(&self, reference: &Position) -> Result<Position, PositionError> {
        self.system.forger.next(&self.system, reference)
    }

    /// Creates the position right before another, to stack an item at the start of a list.
    ///
    /// It subtracts `1` from the `N` section, so the position never gets longer (its `Z` section is dropped).
    ///
    /// With a [`Noise`](crate::Noise) other than `Off` the position ends with that many random digits, so two
    /// clients creating a position in the same place at the same time get different strings (see
    /// [`Options::noise`](crate::Options::noise)).
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    ///
    /// let previous = system.previous(&system.start()?)?;
    /// assert_eq!(previous.to_string(), "mmmml!");
    /// # Ok::<(), staquia::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`PositionError::CollisionRisk`] when the random digits don't fit whole (the position is in the error),
    /// and also:
    ///
    /// [`PositionError::EdgeReached`] when `N` is already the first value (every digit is the zero),
    /// [`PositionError::SystemMismatch`] if the position belongs to another system.
    pub fn previous(&self, reference: &Position) -> Result<Position, PositionError> {
        self.system.forger.previous(&self.system, reference)
    }

    /// Creates a position between two others, to move or insert an item between its neighbors. The order of
    /// the arguments doesn't matter.
    ///
    /// The room left in the `N` section is used first. When the positions are adjacent, the `Z` section takes
    /// the middle value, making the position one digit longer. Moving items again and again into the same gap
    /// makes positions grow until the threshold and the overflow.
    ///
    /// With a [`Noise`](crate::Noise) other than `Off` the position ends with that many random digits, so two
    /// clients creating a position in the same place at the same time get different strings (see
    /// [`Options::noise`](crate::Options::noise)).
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// let start = system.start()?; // "mmmmm!"
    /// let next = system.next(&start)?; // "mmmmn!"
    ///
    /// // Adjacent positions: Z takes the middle value
    /// assert_eq!(system.core(&start, &next)?.to_string(), "mmmmmn");
    ///
    /// // There is room in N between "a!!!!!" and "b!!!!!"
    /// let room = system.core(&system.forge("a")?, &system.forge("b")?)?;
    /// assert_eq!(room.to_string(), "ammmn!");
    /// # Ok::<(), staquia::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`PositionError::CollisionRisk`] when the random digits don't fit whole (the position is in the error),
    /// and also:
    ///
    /// [`PositionError::ThresholdReached`] or [`PositionError::Overflow`] when the gap is too small,
    /// [`PositionError::SystemMismatch`] if a position belongs to another system.
    pub fn core(&self, previous: &Position, next: &Position) -> Result<Position, PositionError> {
        self.system.forger.core(&self.system, previous, next)
    }

    /// The character of the middle digit, the one repeated by [`start`](Self::start).
    ///
    /// Starting a list in the middle of `N` leaves as much room to stack items before the first one as after
    /// the last one.
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert_eq!(system.middle(), 'm');
    /// assert_eq!(system.start()?.to_string(), "mmmmm!");
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn middle(&self) -> char {
        lexicon::middle(&self.system)
    }
}
