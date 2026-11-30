//! The number system that creates the positions.

mod options;
mod presets;

pub use options::Options;

use crate::Position;
use crate::enums::Noise;
use crate::errors::{CreateError, PositionError};
use crate::forger;
use crate::lexicon;
use crate::noise;
use crate::structs::NumberSystem;
use crate::traits::Forger;
use crate::verifier;

/// A lexicographic number system that creates **positions**: short strings that keep the order of a list.
///
/// Sort the items by their position string and you get the order back; moving an item only changes its own
/// position. Create one with [`Staquia::create`] (or [`Staquia::default`]), then use it to create
/// [`Position`]s, or give it to a [`LexicalList`](crate::LexicalList) to keep the positions of your values
/// in sync. Nothing panics: every function that can fail returns a [`Result`].
///
/// A system is a small [`Copy`] value, it never allocates.
///
/// # Example
///
/// ```
/// use staquia::Staquia;
///
/// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
///
/// let start = system.start()?; // "mmmmm!"
/// let next = system.next(&start)?; // "mmmmn!", stacked after start
/// let core = system.core(&start, &next)?; // "mmmmmn", between both
///
/// assert_eq!(core.to_string(), "mmmmmn");
/// assert!(start < core && core < next);
/// # Ok::<(), staquia::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Staquia {
    /// The data of the system: its characters, lengths and noise.
    system: NumberSystem,
}

impl Default for Staquia {
    /// The default system, ready for production, see [`Options::default`]: low noise, so two clients moving an item
    /// into the same gap at the same time get different positions.
    ///
    /// ```
    /// use staquia::{Noise, Staquia};
    ///
    /// let system = Staquia::default();
    /// assert_eq!(system.noise(), Noise::Low);
    /// let start = system.start()?;
    /// assert!(start.to_string().starts_with("ʰʰʰʰʰ")); // and one random digit
    /// assert_eq!(start.len(), 6);
    /// # Ok::<(), staquia::Error>(())
    /// ```
    fn default() -> Self {
        match Self::create_with_options(Options::default()) {
            Ok(system) => system,
            Err(_) => unreachable!("the default options are valid"),
        }
    }
}

impl Staquia {
    /// Creates a number system. Its digits are the `zero` and every character from `first` to `last`,
    /// so its base is `(last - first) + 2` (by their unicode values).
    ///
    /// - `ln`: the fixed length of the `N` section, used to stack items without making positions longer.
    /// - `lz`: the max length of the `Z` section, used when items are moved between two others.
    /// - `threshold`: a factor from `0` to `1`, the threshold is reached at the length
    ///   `ceil((1 - threshold) * (ln + lz))`.
    ///
    /// The characters must be `zero < first <= last`, up to `U+FFFF` and the range from `first` to `last`
    /// can't include the surrogates, so Rust, JavaScript, UTF-8 and UTF-16 compare them in the same order.
    /// `ln + lz` can be at most [`MAX_LENGTH`](crate::MAX_LENGTH).
    ///
    /// # Example
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// // The alphabet: "!" is 0, "a" is 1 and "z" is 26, a base 27 system
    /// let alphabet = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert_eq!(alphabet.base(), 27);
    /// assert_eq!(alphabet.start()?.to_string(), "mmmmm!");
    /// # Ok::<(), staquia::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`CreateError::Order`], [`CreateError::Character`], [`CreateError::Length`] or
    /// [`CreateError::Threshold`] when the configuration breaks one of the rules above.
    pub fn create(
        zero: char,
        first: char,
        last: char,
        ln: usize,
        lz: usize,
        threshold: f64,
    ) -> Result<Self, CreateError> {
        Self::create_with_options(Options {
            zero,
            first,
            last,
            characters: None,
            ln,
            lz,
            threshold,
            noise: Noise::Off,
        })
    }

    /// Creates a number system from its [`Options`]: the same as [`Staquia::create`], but only the fields that
    /// differ from the default system need to be written.
    ///
    /// ```
    /// use staquia::{Noise, Options, Staquia};
    ///
    /// // The default characters, with room for more moves into the same gap
    /// let system = Staquia::create_with_options(Options { lz: 25, ..Options::default() })?;
    /// assert_eq!(system.max_length(), 30);
    ///
    /// // Every field, the same system as `Staquia::create('!', 'a', 'z', 5, 15, 0.15)`
    /// let alphabet = Staquia::create_with_options(Options {
    ///     zero: '!',
    ///     first: 'a',
    ///     last: 'z',
    ///     characters: None,
    ///     ln: 5,
    ///     lz: 15,
    ///     threshold: 0.15,
    ///     noise: Noise::Off,
    /// })?;
    /// assert_eq!(alphabet.base(), 27);
    /// # Ok::<(), staquia::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The same as [`Staquia::create`], and [`CreateError::Noise`] when the noise doesn't leave 2 digits of `lz`.
    pub fn create_with_options(options: Options) -> Result<Self, CreateError> {
        let Options {
            zero,
            first,
            last,
            characters,
            ln,
            lz,
            threshold,
            noise,
        } = options;
        // The setup of the system, step by step: the characters, the lengths and the noise
        let system = match characters {
            Some(set) => NumberSystem::new().use_set(set)?,
            None => NumberSystem::new().use_characters(zero, first, last)?,
        };
        let system = system.use_lengths(ln, lz, threshold)?.use_noise(noise)?;
        Ok(Self { system })
    }

    /// The options of this system, for example to create a similar one with
    /// [`create_with_options`](Self::create_with_options).
    ///
    /// ```
    /// use staquia::{Options, Staquia};
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert_eq!(system.options().first, 'a');
    ///
    /// // The same characters with a longer `N` section
    /// let wider = Staquia::create_with_options(Options { ln: 8, ..system.options() })?;
    /// assert_eq!(wider.start()?.to_string(), "mmmmmmmm!");
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn options(&self) -> Options {
        let system = &self.system;
        Options {
            zero: system.signature.zero(),
            first: system.signature.first(),
            characters: system.signature.set,
            last: system.signature.last(),
            ln: system.ln(),
            lz: system.lz,
            threshold: system.factor,
            noise: system.noise,
        }
    }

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
    /// position created right after it in its gap is a [`PositionError::CollisionRisk`]. Always `false` without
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

    /// The character of the zero digit.
    ///
    /// It is the digit `0`: it only appears in the `Z` section (`start` ends with it) and when a stored string is
    /// completed with [`forge`](Self::forge).
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert_eq!(system.zero(), '!');
    /// assert_eq!(system.forge("ab")?.to_string(), "ab!!!!");
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn zero(&self) -> char {
        self.system.signature.zero()
    }

    /// The character of the first digit (`1`), the smallest character after the zero.
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert_eq!(system.first(), 'a');
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn first(&self) -> char {
        self.system.signature.first()
    }

    /// The character of the last digit (`base - 1`), the largest character of the system.
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert_eq!(system.last(), 'z');
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn last(&self) -> char {
        self.system.signature.last()
    }

    /// The base of the system: the zero plus the characters from `first` to `last`, `(last - first) + 2`.
    ///
    /// A bigger base gives more room in each digit, so positions stay shorter for the same number of items and
    /// moves.
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// // "!" plus the 26 letters from "a" to "z"
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert_eq!(system.base(), 27);
    ///
    /// assert_eq!(Staquia::default().base(), 1027);
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn base(&self) -> u32 {
        self.system.base as u32
    }

    /// The fixed length of the `N` section.
    ///
    /// `N` is used to stack items before or after the others ([`next`](Self::next) and
    /// [`previous`](Self::previous)), so it never grows: with base `b` it holds `b^ln` values.
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert_eq!(system.ln(), 5);
    /// assert_eq!(system.start()?.n().len(), 5);
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn ln(&self) -> usize {
        self.system.ln()
    }

    /// The max length of the `Z` section.
    ///
    /// `Z` grows by one digit each time an item is moved between two adjacent positions
    /// ([`core`](Self::core)), so `lz` limits how many times the same gap can be split before the list needs a
    /// [`rebalance`](crate::LexicalList::rebalance).
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert_eq!(system.lz(), 15);
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn lz(&self) -> usize {
        self.system.lz
    }

    /// The max length of a position, `ln + lz`. A longer position is a [`PositionError::Overflow`].
    ///
    /// ```
    /// use staquia::{PositionError, Staquia};
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert_eq!(system.max_length(), 20);
    ///
    /// let too_long = "a".repeat(21);
    /// assert!(matches!(system.forge(&too_long), Err(PositionError::Overflow { length: 21, limit: 20, .. })));
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn max_length(&self) -> usize {
        self.system.lmax
    }

    /// The length at which a position reaches the threshold: `ceil((1 - threshold) * (ln + lz))`.
    ///
    /// A position of this length or longer is still created, but returned inside a
    /// [`PositionError::ThresholdReached`], a warning that the list is close to an overflow and should be
    /// [rebalanced](crate::LexicalList::rebalance).
    ///
    /// ```
    /// use staquia::{PositionError, Staquia};
    ///
    /// // ceil((1 - 0.15) * 20) = 17
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert_eq!(system.threshold_length(), 17);
    ///
    /// let long = "a".repeat(17);
    /// assert!(matches!(system.forge(&long), Err(PositionError::ThresholdReached { length: 17, .. })));
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn threshold_length(&self) -> usize {
        self.system.lthreshold
    }

    /// Creates a position from its digits (`N` followed by `Z`, the most significant first), the inverse
    /// of [`Position::digits`]. `N` takes the `ln` most significant digits.
    ///
    /// # Example
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// let start = system.start()?;
    ///
    /// // Rebuilds the same position from its digits
    /// let copy = system.from_digits(start.digits())?;
    /// assert_eq!(copy.to_string(), "mmmmm!");
    /// # Ok::<(), staquia::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`PositionError::Overflow`] if the position is too long, [`PositionError::ThresholdReached`] if it
    /// reached the threshold. A digit bigger than the last digit of the system is reported as an
    /// [`PositionError::InvalidCharacter`] with the character it would have.
    pub fn from_digits(&self, digits: &[u16]) -> Result<Position, PositionError> {
        forger::from_digits(&self.system, digits)
    }

    /// Creates a position from its string, for example one stored in a database.
    ///
    /// When the string is shorter than the `N` section (`ln` characters), `N` is completed with zeroes
    /// **to the right**, which keeps the string order (`"xy"` becomes `"xy!!!!"`).
    ///
    /// # Example
    ///
    /// ```
    /// use staquia::{PositionError, Staquia};
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    ///
    /// assert_eq!(system.forge("xy")?.to_string(), "xy!!!!");
    ///
    /// // Every character must be a digit of the system: the zero or a character from first to last
    /// let invalid = system.forge("abC");
    /// assert!(matches!(invalid, Err(PositionError::InvalidCharacter { character: 'C', index: 2 })));
    /// # Ok::<(), staquia::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`PositionError::InvalidCharacter`] for a character that is not a digit of the system,
    /// [`PositionError::Overflow`] if it is too long, [`PositionError::ThresholdReached`] if it reached the
    /// threshold.
    pub fn forge(&self, string: &str) -> Result<Position, PositionError> {
        forger::forge(&self.system, string)
    }

    /// Creates the recommended first position of a list: the middle digit repeated in the whole `N`
    /// section, so there is the same room to stack items before and after it.
    ///
    /// With a [`Noise`](crate::Noise) other than `Off` the position ends with that many random digits, so two
    /// clients creating a position in the same place at the same time get different strings (see
    /// [`Options::noise`](crate::Options::noise)).
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// // The middle digit of "a" to "z" (with the zero "!") is "m"
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert_eq!(system.start()?.to_string(), "mmmmm!");
    /// # Ok::<(), staquia::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`PositionError::CollisionRisk`] when the random digits don't fit whole (the position is in the error),
    /// and also:
    ///
    /// [`PositionError::ThresholdReached`] when `ln` alone reaches the threshold of the system.
    pub fn start(&self) -> Result<Position, PositionError> {
        self.system.forger.start(&self.system)
    }

    /// Creates the position right after another, to stack an item at the end of a list.
    ///
    /// It adds `1` to the `N` section, so the position never gets longer (its `Z` section is dropped).
    ///
    /// With a [`Noise`](crate::Noise) other than `Off` the position ends with that many random digits, so two
    /// clients creating a position in the same place at the same time get different strings (see
    /// [`Options::noise`](crate::Options::noise)).
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    ///
    /// let next = system.next(&system.start()?)?;
    /// assert_eq!(next.to_string(), "mmmmn!");
    /// # Ok::<(), staquia::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`PositionError::CollisionRisk`] when the random digits don't fit whole (the position is in the error),
    /// and also:
    ///
    /// [`PositionError::EdgeReached`] when `N` is already the last value (every digit is `last`),
    /// [`PositionError::SystemMismatch`] if the position belongs to another system.
    pub fn next(&self, reference: &Position) -> Result<Position, PositionError> {
        self.system.forger.next(&self.system, reference)
    }

    /// Creates the position right before another, to stack an item at the start of a list.
    ///
    /// It subtracts `1` from the `N` section, so the position never gets longer (its `Z` section is dropped).
    ///
    /// With a [`Noise`](crate::Noise) other than `Off` the position ends with that many random digits, so two
    /// clients creating a position in the same place at the same time get different strings (see
    /// [`Options::noise`](crate::Options::noise)).
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    ///
    /// let previous = system.previous(&system.start()?)?;
    /// assert_eq!(previous.to_string(), "mmmml!");
    /// # Ok::<(), staquia::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`PositionError::CollisionRisk`] when the random digits don't fit whole (the position is in the error),
    /// and also:
    ///
    /// [`PositionError::EdgeReached`] when `N` is already the first value (every digit is the zero),
    /// [`PositionError::SystemMismatch`] if the position belongs to another system.
    pub fn previous(&self, reference: &Position) -> Result<Position, PositionError> {
        self.system.forger.previous(&self.system, reference)
    }

    /// Creates a position between two others, to move or insert an item between its neighbors. The order of
    /// the arguments doesn't matter.
    ///
    /// The room left in the `N` section is used first. When the positions are adjacent, the `Z` section takes
    /// the middle value, making the position one digit longer. Moving items again and again into the same gap
    /// makes positions grow until the threshold and the overflow.
    ///
    /// With a [`Noise`](crate::Noise) other than `Off` the position ends with that many random digits, so two
    /// clients creating a position in the same place at the same time get different strings (see
    /// [`Options::noise`](crate::Options::noise)).
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// let start = system.start()?; // "mmmmm!"
    /// let next = system.next(&start)?; // "mmmmn!"
    ///
    /// // Adjacent positions: Z takes the middle value
    /// assert_eq!(system.core(&start, &next)?.to_string(), "mmmmmn");
    ///
    /// // There is room in N between "a!!!!!" and "b!!!!!"
    /// let room = system.core(&system.forge("a")?, &system.forge("b")?)?;
    /// assert_eq!(room.to_string(), "ammmn!");
    /// # Ok::<(), staquia::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`PositionError::CollisionRisk`] when the random digits don't fit whole (the position is in the error),
    /// and also:
    ///
    /// [`PositionError::ThresholdReached`] or [`PositionError::Overflow`] when the gap is too small,
    /// [`PositionError::SystemMismatch`] if a position belongs to another system.
    pub fn core(&self, previous: &Position, next: &Position) -> Result<Position, PositionError> {
        self.system.forger.core(&self.system, previous, next)
    }

    /// The character of the middle digit, the one repeated by [`start`](Self::start).
    ///
    /// Starting a list in the middle of `N` leaves as much room to stack items before the first one as after
    /// the last one.
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert_eq!(system.middle(), 'm');
    /// assert_eq!(system.start()?.to_string(), "mmmmm!");
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn middle(&self) -> char {
        lexicon::middle(&self.system)
    }

    /// Whether the position is longer than the [maximum length](Self::max_length) of this system.
    ///
    /// A system never creates such a position, but one created by a system with a longer `Z` section (and the
    /// same characters and `ln`) can be: use it before mixing positions of both systems.
    ///
    /// ```
    /// use staquia::{Options, Staquia};
    ///
    /// let short = Staquia::create('!', 'a', 'z', 5, 5, 0.0)?;
    /// let long = Staquia::create_with_options(Options { lz: 15, ..short.options() })?;
    ///
    /// let position = long.forge("mmmmmabcdefg")?; // 12 characters
    /// assert!(short.has_overflow(&position)); // more than 5 + 5
    /// assert!(!long.has_overflow(&position));
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn has_overflow(&self, position: &Position) -> bool {
        verifier::has_overflow(&self.system, position)
    }

    /// Whether the position reached the [threshold length](Self::threshold_length) of this system.
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert!(!system.is_threshold_reached(&system.start()?));
    ///
    /// // A position at the threshold is still created, inside the error
    /// let error = system.forge(&"a".repeat(17)).unwrap_err();
    /// let position = error.position().copied().unwrap();
    /// assert!(system.is_threshold_reached(&position));
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn is_threshold_reached(&self, position: &Position) -> bool {
        verifier::is_threshold_reached(&self.system, position)
    }

    /// Whether the position was created by this system, or by one with the same characters and `ln` (its
    /// signature). Positions of another system can't be given to this one: they are a
    /// [`PositionError::SystemMismatch`](crate::PositionError::SystemMismatch).
    ///
    /// ```
    /// use staquia::{PositionError, Staquia};
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// let other = Staquia::default();
    ///
    /// let position = other.start()?;
    /// assert!(other.owns(&position));
    /// assert!(!system.owns(&position));
    /// assert!(matches!(system.next(&position), Err(PositionError::SystemMismatch { .. })));
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn owns(&self, position: &Position) -> bool {
        verifier::owns(&self.system, position)
    }

    /// The data of the system, for the lists and the aggregates of this crate.
    pub(crate) fn system(&self) -> &NumberSystem {
        &self.system
    }
}
