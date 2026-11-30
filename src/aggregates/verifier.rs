//! The checks of a position against a system (JavaScript `IOverflowVerifier`).

use crate::Position;
use crate::structs::NumberSystem;

/// Whether the position is longer than the maximum length of the system.
pub(crate) fn has_overflow(system: &NumberSystem, position: &Position) -> bool {
    position.measured() > system.lmax
}

/// Whether the position reached the threshold length of the system.
pub(crate) fn is_threshold_reached(system: &NumberSystem, position: &Position) -> bool {
    position.measured() >= system.lthreshold
}

/// Whether the position has the signature of the system (its characters and `ln`).
pub(crate) fn owns(system: &NumberSystem, position: &Position) -> bool {
    *position.signature() == system.signature
}
