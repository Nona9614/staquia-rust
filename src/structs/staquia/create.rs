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
    /// A `const fn`: with values known while compiling, [`staquia!`](crate::staquia!) runs it in a `const` and turns
    /// a broken rule into a compile error instead of a `Result`.
    ///
    /// # Errors
    ///
    /// [`CreateError::Order`], [`CreateError::Character`], [`CreateError::Length`] or
    /// [`CreateError::Threshold`] when the configuration breaks one of the rules above.
    pub const fn create(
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
    /// A `const fn`: with values known while compiling, [`staquia!`](crate::staquia!) runs it in a `const` and turns
    /// a broken rule into a compile error instead of a `Result`.
    ///
    /// # Errors
    ///
    /// The same as [`Staquia::create`], and [`CreateError::Noise`] when the noise doesn't leave 2 digits of `lz`.
    pub const fn create_with_options(options: Options) -> Result<Self, CreateError> {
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
        // (`match` instead of `?`, which can't run in a `const`)
        let system = match characters {
            Some(set) => NumberSystem::new().use_set(set),
            None => NumberSystem::new().use_characters(zero, first, last),
        };
        let system = match system {
            Ok(system) => system.use_lengths(ln, lz, threshold),
            Err(error) => return Err(error),
        };
        let system = match system {
            Ok(system) => system.use_noise(noise),
            Err(error) => return Err(error),
        };
        match system {
            Ok(system) => Ok(Self { system }),
            Err(error) => Err(error),
        }
    }

    /// Changes this system to these options when the program runs, for example after reading them from the
    /// settings of the app. They are validated like [`create_with_options`](Self::create_with_options); on error
    /// the system keeps its current options.
    ///
    /// ```
    /// use staquia::{CreateError, Options, Staquia};
    ///
    /// let mut system = Staquia::alphabet();
    /// system.configure(Options { ln: 8, ..system.options() })?;
    /// assert_eq!(system.ln(), 8);
    ///
    /// assert_eq!(system.configure(Options { ln: 0, ..system.options() }), Err(CreateError::Length { ln: 0, lz: 20 }));
    /// assert_eq!(system.ln(), 8);
    /// # Ok::<(), staquia::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The errors of [`create_with_options`](Self::create_with_options).
    pub fn configure(&mut self, options: Options) -> Result<(), CreateError> {
        *self = Self::create_with_options(options)?;
        Ok(())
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
    pub const fn options(&self) -> Options {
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
