//! The forger with noise (JavaScript `entities/noisy-forger`).

use crate::Position;
use crate::errors::PositionError;
use crate::forger::{core, next, previous, start};
use crate::noise;
use crate::structs::NumberSystem;
use crate::traits::SystemForger;

/// The forger with noise: the functions of the `forger` aggregate with the random digits of the `noise` aggregate
/// (JavaScript `entities/noisy-forger`).
pub(crate) struct Noisy;

impl SystemForger for Noisy {
    fn start(&self, system: &NumberSystem) -> Result<Position, PositionError> {
        noise::jitter(system, start(system))
    }

    fn next(&self, system: &NumberSystem, reference: &Position) -> Result<Position, PositionError> {
        noise::jitter(system, next(system, reference))
    }

    fn previous(
        &self,
        system: &NumberSystem,
        reference: &Position,
    ) -> Result<Position, PositionError> {
        noise::jitter(system, previous(system, reference))
    }

    fn core(
        &self,
        system: &NumberSystem,
        before: &Position,
        after: &Position,
    ) -> Result<Position, PositionError> {
        if let Some(noisy) = noise::jitter_between(system, before, after) {
            return noisy;
        }
        // Not even one random digit fits: the deterministic position, as a collision risk
        match core(system, before, after) {
            Ok(position) | Err(PositionError::ThresholdReached { position, .. }) => {
                Err(PositionError::CollisionRisk {
                    position,
                    random: 0,
                })
            }
            Err(error) => Err(error),
        }
    }
}
