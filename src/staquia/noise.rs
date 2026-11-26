//! The random digits at the end of the new positions.

use core::sync::atomic::{AtomicU64, Ordering};
use std::hash::{BuildHasher, Hasher, RandomState};

use super::Staquia;
use crate::algorithms::vectors::{add, divide, substract};
use crate::{Position, PositionError};

/// How many random digits end every new position: `Off` (none, the default), `Low` (1) or `High` (2).
///
/// When two clients move an item into the same gap at the same time, without noise both get the same position
/// (and the unique constraint of the database rejects one). With noise they get different strings, so both
/// writes succeed and the two items keep an arbitrary but stable order. The odds that two positions created at
/// the same time collide are about `1 / (base^(r-1) * (base-1))` with `r` digits: 1 in about a million for the
/// default system with `High`.
///
/// The digits are taken from `lz`: [`Staquia::create_with_options`] needs `lz >= digits + 2`. Only the
/// positions created by [`start`](Staquia::start), [`next`](Staquia::next), [`previous`](Staquia::previous) and
/// [`core`](Staquia::core) are noisy: spacing them again (`rebalance`, `sort_by`, `set_untrusted`, `repair`)
/// is always deterministic.
///
/// ```
/// use staquia::{Noise, Options, Staquia};
///
/// let system = Staquia::create_with_options(Options { noise: Noise::High, ..Options::alphabet() })?;
/// let start = system.start()?;
/// assert_eq!(start.len(), 7); // "mmmmm" and two random digits
/// assert!(start.to_string().starts_with("mmmmm"));
/// # Ok::<(), staquia::Error>(())
/// ```
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Noise {
    /// No random digits: the same operations always create the same positions.
    #[default]
    Off,
    /// One random digit.
    Low,
    /// Two random digits.
    High,
}

impl Noise {
    /// The number of random digits.
    ///
    /// ```
    /// use staquia::Noise;
    ///
    /// assert_eq!(Noise::Off.digits(), 0);
    /// assert_eq!(Noise::Low.digits(), 1);
    /// assert_eq!(Noise::High.digits(), 2);
    /// ```
    pub const fn digits(self) -> usize {
        match self {
            Self::Off => 0,
            Self::Low => 1,
            Self::High => 2,
        }
    }
}

/// The default random source of the noise: a number from `0` (included) to `1` (excluded), from the random
/// keys of the standard library's `RandomState` (seeded by the operating system), without dependencies.
///
/// Replace it with [`Options::random`](crate::Options::random), for example with a seeded generator in tests.
///
/// ```
/// let x = staquia::default_random();
/// assert!((0.0..1.0).contains(&x));
/// ```
pub fn default_random() -> f64 {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let mut hasher = RandomState::new().build_hasher();
    hasher.write_u64(COUNTER.fetch_add(1, Ordering::Relaxed));
    (hasher.finish() >> 11) as f64 / (1u64 << 53) as f64
}

impl Staquia {
    /// `count` random digits: the last one is never the zero, so the position never ends with it (a position
    /// and the same one ending with zeroes are different strings but equal positions).
    fn random_digits(&self, count: usize) -> impl Iterator<Item = u16> + '_ {
        let base = u64::from(self.base());
        (0..count).map(move |k| {
            let last = k + 1 == count;
            let choices = if last { base - 1 } else { base };
            // `x * choices` can round up to `choices` when `x` is very close to 1
            let digit = (((self.random)() * choices as f64) as u64).min(choices - 1);
            (digit + u64::from(last)) as u16
        })
    }

    /// The position with these digits and the random ones. When they don't fit whole in `ln + lz`, as many as
    /// fit, returned inside a [`PositionError::CollisionRisk`].
    fn with_noise(&self, digits: &[u16]) -> Result<Position, PositionError> {
        let wanted = self.noise.digits();
        let random = wanted.min(self.lmax.saturating_sub(digits.len()));
        let all: Vec<u16> = digits
            .iter()
            .copied()
            .chain(self.random_digits(random))
            .collect();
        let position = self.from_digits(&all);
        if random == wanted {
            return position;
        }
        match position {
            Ok(position) | Err(PositionError::ThresholdReached { position, .. }) => {
                Err(PositionError::CollisionRisk { position, random })
            }
            Err(error) => Err(error),
        }
    }

    /// Adds the noise to a stacked position (`start`, `next`, `previous`): its `N` and the random digits.
    pub(super) fn noisy_stack(
        &self,
        exact: Result<Position, PositionError>,
    ) -> Result<Position, PositionError> {
        if self.noise == super::Noise::Off {
            return exact;
        }
        match exact {
            Ok(position) | Err(PositionError::ThresholdReached { position, .. }) => {
                self.with_noise(position.n())
            }
            Err(error) => Err(error),
        }
    }

    /// A position between two others that ends with the random digits.
    ///
    /// The deterministic part `U` is the shortest integer of `width` digits (from `ln`) whose whole range of
    /// suffixes is between both positions: `U >= previous` and `U + 1 <= next`. So any random digits after it
    /// keep the order of the strings (`U` is never the start of `next`). The JavaScript `core` does the same,
    /// digit by digit, so both languages create the same positions with the same random numbers.
    pub(super) fn noisy_core(
        &self,
        previous: &Position,
        next: &Position,
    ) -> Result<Position, PositionError> {
        if self.noise == super::Noise::Off {
            return self.exact_core(previous, next);
        }
        self.verify(previous)?;
        self.verify(next)?;
        let (low, high) = if previous > next {
            (next, previous)
        } else {
            (previous, next)
        };
        let (low, high) = (low.digits(), high.digits());
        let base = u64::from(self.base());
        for width in self.ln()..self.lmax {
            // `width + 1` digits, the most significant first: the first one only holds a carry
            let read = |digits: &[u16]| -> Vec<u64> {
                core::iter::once(0)
                    .chain((0..width).map(|i| digits.get(i).map_or(0, |d| u64::from(*d))))
                    .collect()
            };
            // The smallest `U` not below `previous`, and the first one past the room before `next`
            let mut first = read(low);
            if low.iter().skip(width).any(|digit| *digit != 0) {
                add(&mut first, &[1], base);
            }
            let end = read(high);
            if end <= first {
                continue;
            }
            // The middle of `first..end`
            let mut one = vec![0; end.len()];
            if let Some(last) = one.last_mut() {
                *last = 1;
            }
            let span = substract(&substract(&end, &first, base), &one, base);
            add(&mut first, &divide(&span, 2, base), base);
            let digits: Vec<u16> = first[1..].iter().map(|digit| *digit as u16).collect();
            return self.with_noise(&digits);
        }
        // Not even one random digit fits: the position without noise
        match self.exact_core(previous, next) {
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
