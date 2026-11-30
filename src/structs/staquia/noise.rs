//! The noise of a system: its level, turning it off and on, and the collision risk of a position.

use super::Staquia;
use crate::Position;
use crate::enums::Noise;
use crate::noise;

impl Staquia {
    /// How many random digits end every new position, see [`Noise`].
    ///
    /// ```
    /// use staquia::{Noise, Options, Staquia};
    ///
    /// assert_eq!(Staquia::default().noise(), Noise::Low);
    /// let system = Staquia::create_with_options(Options { noise: Noise::High, ..Options::default() })?;
    /// assert_eq!(system.noise(), Noise::High);
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn noise(&self) -> Noise {
        self.system.noise
    }

    /// Turns the noise back on after [`deterministic`](Self::deterministic): the new positions end with the random
    /// digits of [`noise`](Self::noise) again (nothing changes for a system without noise).
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let mut system = Staquia::alphabet();
    /// system.deterministic();
    /// assert_eq!(system.start()?.to_string(), "mmmmm!");
    /// system.noisy();
    /// assert_eq!(system.start()?.len(), 6); // "mmmmm" and one random digit
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn noisy(&mut self) {
        self.system.noisy();
    }

    /// Turns the noise off until [`noisy`](Self::noisy): the new positions are the same on every run, like a
    /// system without noise. The noise level of the system doesn't change.
    pub fn deterministic(&mut self) {
        self.system.deterministic();
    }

    /// Whether the random digits can't fit whole after this position: it is longer than `ln + lz - noise`, so a
    /// position created right after it in its gap is a [`PositionError::CollisionRisk`](crate::PositionError::CollisionRisk). Always `false` without
    /// noise. Repair the positions around it (see [`LexicalList::repair`](crate::LexicalList::repair)).
    ///
    /// ```
    /// use staquia::{Noise, Options, Staquia};
    ///
    /// let system = Staquia::create_with_options(Options { lz: 6, threshold: 0.0, noise: Noise::High, ..Options::alphabet() })?;
    /// // `ln + lz - noise` is 9
    /// assert!(!system.is_collision_risk(&system.forge("mmmmmmmmm")?));
    /// assert!(system.is_collision_risk(&system.forge("mmmmmmmmmm")?));
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn is_collision_risk(&self, position: &Position) -> bool {
        noise::is_collision_risk(&self.system, position)
    }
}
