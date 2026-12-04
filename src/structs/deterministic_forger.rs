//! The forger without noise (JavaScript `entities/deterministic-forger`).

use crate::Position;
use crate::errors::PositionError;
use crate::forger::{core, next, previous, start};
use crate::structs::NumberSystem;
use crate::traits::SystemForger;

/// The forger without noise: the functions of the `forger` aggregate (JavaScript `entities/deterministic-forger`).
pub(crate) struct Deterministic;

impl SystemForger for Deterministic {
    fn start(&self, system: &NumberSystem) -> Result<Position, PositionError> {
        start(system)
    }

    fn next(&self, system: &NumberSystem, reference: &Position) -> Result<Position, PositionError> {
        next(system, reference)
    }

    fn previous(
        &self,
        system: &NumberSystem,
        reference: &Position,
    ) -> Result<Position, PositionError> {
        previous(system, reference)
    }

    fn core(
        &self,
        system: &NumberSystem,
        before: &Position,
        after: &Position,
    ) -> Result<Position, PositionError> {
        core(system, before, after)
    }
}
