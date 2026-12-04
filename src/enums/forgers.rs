//! Which forger a system uses.

use crate::Position;
use crate::errors::PositionError;
use crate::structs::NumberSystem;
use crate::structs::{Deterministic, Noisy};
use crate::traits::SystemForger;

/// The forger in use by a system, without `dyn`: a `match` dispatches to [`Deterministic`](crate::structs::Deterministic) or [`Noisy`](crate::structs::Noisy).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Forgers {
    Deterministic,
    Noisy,
}

impl SystemForger for Forgers {
    fn start(&self, system: &NumberSystem) -> Result<Position, PositionError> {
        match self {
            Self::Deterministic => Deterministic.start(system),
            Self::Noisy => Noisy.start(system),
        }
    }

    fn next(&self, system: &NumberSystem, reference: &Position) -> Result<Position, PositionError> {
        match self {
            Self::Deterministic => Deterministic.next(system, reference),
            Self::Noisy => Noisy.next(system, reference),
        }
    }

    fn previous(
        &self,
        system: &NumberSystem,
        reference: &Position,
    ) -> Result<Position, PositionError> {
        match self {
            Self::Deterministic => Deterministic.previous(system, reference),
            Self::Noisy => Noisy.previous(system, reference),
        }
    }

    fn core(
        &self,
        system: &NumberSystem,
        before: &Position,
        after: &Position,
    ) -> Result<Position, PositionError> {
        match self {
            Self::Deterministic => Deterministic.core(system, before, after),
            Self::Noisy => Noisy.core(system, before, after),
        }
    }
}
