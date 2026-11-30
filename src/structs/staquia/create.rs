//! Creating a system from its configuration, and reading it back.

use super::{Options, Staquia};
use crate::enums::Noise;
use crate::errors::CreateError;
use crate::structs::NumberSystem;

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
}
