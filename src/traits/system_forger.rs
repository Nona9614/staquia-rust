//! The contract of the forgers of a system (JavaScript `interfaces/forger`).

use crate::Position;
use crate::errors::PositionError;
use crate::structs::NumberSystem;

/// Creates the positions of a system: the same contract for the deterministic and the noisy forger (JavaScript
/// `IForger`).
pub(crate) trait SystemForger {
    /// The first position of a list.
    fn start(&self, system: &NumberSystem) -> Result<Position, PositionError>;
    /// The position right after another.
    fn next(&self, system: &NumberSystem, reference: &Position) -> Result<Position, PositionError>;
    /// The position right before another.
    fn previous(
        &self,
        system: &NumberSystem,
        reference: &Position,
    ) -> Result<Position, PositionError>;
    /// A position between two others.
    fn core(
        &self,
        system: &NumberSystem,
        previous: &Position,
        next: &Position,
    ) -> Result<Position, PositionError>;
}
