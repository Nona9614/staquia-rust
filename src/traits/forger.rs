//! The public contract of creating and reading positions (JavaScript `IForger`, C# `IForger`).

use crate::Position;
use crate::errors::PositionError;

/// Creates and reads positions. [`Staquia`](crate::Staquia) implements it; write your code against it to swap the
/// system (a fake in your tests, a wrapper that logs or counts).
///
/// The methods of [`Staquia`](crate::Staquia) work without importing this trait; import it to use a system
/// generically.
///
/// ```
/// use staquia::{Forger, Position, PositionError, Staquia};
///
/// // Depends on the trait only: the system in production, anything that implements it in a test
/// fn between(forger: &impl Forger, before: &Position, after: &Position) -> Result<String, PositionError> {
///     Ok(forger.core(before, after)?.to_string())
/// }
///
/// let mut system = Staquia::alphabet();
/// system.deterministic();
/// let start = system.start()?;
/// assert_eq!(between(&system, &start, &system.next(&start)?)?, "mmmmmn");
/// # Ok::<(), staquia::Error>(())
/// ```
pub trait Forger {
    /// The first position of a list: the middle digit repeated in the whole `N`.
    ///
    /// # Errors
    ///
    /// A [`PositionError`] when the system can't create it.
    fn start(&self) -> Result<Position, PositionError>;

    /// The position right after another: `N + 1`, so stacking never makes positions longer.
    ///
    /// # Errors
    ///
    /// A [`PositionError`] at the edge of `N` or for a position of another system.
    fn next(&self, reference: &Position) -> Result<Position, PositionError>;

    /// The position right before another: `N - 1`.
    ///
    /// # Errors
    ///
    /// A [`PositionError`] at the edge of `N` or for a position of another system.
    fn previous(&self, reference: &Position) -> Result<Position, PositionError>;

    /// A position between two others, in either order.
    ///
    /// # Errors
    ///
    /// A [`PositionError`] when there is no room left or a position is of another system.
    fn core(&self, previous: &Position, next: &Position) -> Result<Position, PositionError>;

    /// The position of a string, checking that every character is a digit of the system.
    ///
    /// # Errors
    ///
    /// A [`PositionError`] for an invalid character or a string that is too long.
    fn forge(&self, string: &str) -> Result<Position, PositionError>;

    /// The position of its digits, `N` followed by `Z`, the most significant first.
    ///
    /// # Errors
    ///
    /// A [`PositionError`] for a digit outside the system or too many digits.
    // The name of the method in every language (and of `Staquia::from_digits`): it reads digits of this system
    #[allow(clippy::wrong_self_convention)]
    fn from_digits(&self, digits: &[u16]) -> Result<Position, PositionError>;
}
