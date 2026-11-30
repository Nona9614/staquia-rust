//! The noise (JavaScript `aggregates/noise`): its random source, and the random digits at the end of the new
//! positions of a [`NumberSystem`] with noise (used by its [`Noisy`](crate::structs::Noisy) forger). The random
//! digits only ever go into `Z`, after the digits of the deterministic position.

mod random;

pub use random::noise_seed;
pub(crate) use random::random;

use core::cmp::Ordering;

use crate::Position;
use crate::algorithms;
use crate::composer;
use crate::errors::PositionError;
use crate::forger;
use crate::structs::{Digits, NumberSystem};

/// `Z` followed by the random digits that fit in `lz` (up to `lr`). The last random digit is never the zero, so a
/// position never ends with it: a position and the same one ending with zeroes are different strings but equal
/// positions.
pub(crate) fn pollute(system: &NumberSystem, z: &Digits) -> Digits {
    let count = system.lr.min(system.lz.saturating_sub(z.length()));
    let mut polluted = z.duplicate();
    polluted.extend(count as i32);
    // From the most significant random digit to the last one
    for n in (0..count).rev() {
        let last = n == 0;
        let choices = if last { system.base - 1 } else { system.base };
        // `random() * choices` can round up to `choices` when `random()` is very close to 1
        let digit = ((random() * f64::from(choices)) as i32).min(choices - 1);
        polluted.set(n as i32, if last { digit + 1 } else { digit });
    }
    polluted
}

/// The position with this `N` and this deterministic `Z`, polluted. When the random digits don't fit whole the
/// position is returned inside a [`PositionError::CollisionRisk`].
fn assemble(system: &NumberSystem, n: &Digits, z: &Digits) -> Result<Position, PositionError> {
    let polluted = pollute(system, z);
    let random = polluted.length() - z.length();
    let ln = system.ln() as i32;
    let position = forger::result(system, system.ln() + polluted.length(), || {
        Position::new(
            system.signature,
            (0..ln).rev().map(|i| n.get(i) as u16),
            (polluted.lower..=polluted.upper)
                .rev()
                .map(|i| polluted.get(i) as u16),
        )
    });
    if random == system.lr {
        return position;
    }
    match position {
        Ok(position) | Err(PositionError::ThresholdReached { position, .. }) => {
            Err(PositionError::CollisionRisk { position, random })
        }
        Err(error) => Err(error),
    }
}

/// A stacked position (`start`, `next`, `previous`) with its `Z` replaced by the random digits: its `N` doesn't
/// change, and the zero that ends a stacked position becomes the noise.
pub(crate) fn jitter(
    system: &NumberSystem,
    exact: Result<Position, PositionError>,
) -> Result<Position, PositionError> {
    match exact {
        Ok(position) | Err(PositionError::ThresholdReached { position, .. }) => assemble(
            system,
            &Digits::from_slice(position.n()),
            &Digits::from_slice(&[]),
        ),
        Err(error) => Err(error),
    }
}

/// A position between two others that ends with the random digits (the noisy `core`), or `None` when not even one
/// random digit fits (the noisy forger then uses the deterministic position).
///
/// The deterministic part `U` is the shortest integer of `width` digits (from `ln`) whose suffixes are all between
/// both positions: from the `ceil` of `previous` to the `floor` of `next` (excluded). `U` is the middle of that range,
/// so it is never the start of `next`, and any random digits after it keep the order of the strings.
pub(crate) fn jitter_between(
    system: &NumberSystem,
    previous: &Position,
    next: &Position,
) -> Option<Result<Position, PositionError>> {
    if let Err(error) = forger::verify(system, previous).and(forger::verify(system, next)) {
        return Some(Err(error));
    }
    let (low, high) = if previous > next {
        (next, previous)
    } else {
        (previous, next)
    };
    let ln = system.ln();
    // At least one random digit must fit: `width < lmax`
    for width in ln..system.lmax {
        let first = composer::ceil(system.base, low, width);
        let end = composer::floor(high, width);
        if end.compare(&first) != Ordering::Greater {
            continue;
        }
        let mut middle = algorithms::between(system.base, &first, &end, true);
        // Rounded down when the middle is not exact: still before `end`
        if middle.lower < 0 {
            middle.remove(-1);
            middle.lower = 0;
        }
        if middle.upper < width as i32 - 1 {
            middle.expand(width as i32 - 1 - middle.upper);
        }
        // `N` is the first `ln` digits, the deterministic `Z` the rest
        let mut n = middle.duplicate();
        n.shrink((width - ln) as i32);
        let mut z = middle.duplicate();
        if width > ln {
            for _ in 0..ln {
                z.pop();
            }
        } else {
            z = Digits::from_slice(&[]);
        }
        return Some(assemble(system, &n, &z));
    }
    None
}

/// Whether the random digits can't fit whole after this position: its length (measured when it was created) is
/// above `ln + lu`. Always `false` without noise (`lu = lz`).
pub(crate) fn is_collision_risk(system: &NumberSystem, position: &Position) -> bool {
    position.measured() > system.ln() + system.lu
}
