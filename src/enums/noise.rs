//! The noise levels of a system (JavaScript `unions/noise`).

/// How many random digits end every new position: `Off` (none, the default), `Low` (1) or `High` (2).
///
/// When two clients move an item into the same gap at the same time, without noise both get the same position
/// (and the unique constraint of the database rejects one). With noise they get different strings, so both
/// writes succeed and the two items keep an arbitrary but stable order. The odds that two positions created at
/// the same time collide are about `1 / (base^(r-1) * (base-1))` with `r` digits: 1 in about a million for the
/// default system with `High`.
///
/// The digits are taken from `lz`: [`Staquia::create_with_options`](crate::Staquia::create_with_options) needs `lz >= digits + 2`. Only the
/// positions created by [`start`](crate::Staquia::start), [`next`](crate::Staquia::next), [`previous`](crate::Staquia::previous) and
/// [`core`](crate::Staquia::core) are noisy: spacing them again (`rebalance`, `sort_by`, `set_untrusted`, `repair`)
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
