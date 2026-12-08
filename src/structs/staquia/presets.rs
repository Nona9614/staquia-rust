//! The ready to use systems, and systems from a set of characters.

use super::options::{ASCII, BASE36, URL_SAFE};
use super::{Options, Staquia};
use crate::enums::{Forgers, Noise};
use crate::errors::CreateError;
use crate::structs::{NumberSystem, Signature};

// The presets write their data by hand instead of running `create`: they never fail, need no `Result` and are
// `const fn`, usable in a `const` or a `static`. `tests/rust_presets.rs` proves each one equals
// `Staquia::create_with_options` with its options.
impl Staquia {
    /// The default system, ready for production, see [`Options::default`]: low noise, so two clients moving an item
    /// into the same gap at the same time get different positions. The same as the `Default` trait, as a
    /// `const fn`: usable in a `const` or a `static` (`static SYSTEM: Staquia = Staquia::default();`).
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
    #[allow(clippy::should_implement_trait)]
    pub const fn default() -> Self {
        Self {
            system: NumberSystem {
                signature: Signature::new('!', '\u{00B0}', '\u{04B1}', 5, None),
                base: 1027,
                lz: 20,
                lmax: 25,
                lthreshold: 22,
                factor: 0.15,
                noise: Noise::Low,
                lr: 1,
                lu: 19,
                forger: Forgers::Noisy,
            },
        }
    }

    /// The alphabet system, see [`Options::alphabet`]: readable positions like `"mmmmm!"` (base `27`), with low
    /// noise.
    ///
    /// A `const fn` with its data written by hand: it never fails, and works in a `const` or a `static`.
    ///
    /// ```
    /// use staquia::{Staquia, noise_seed};
    ///
    /// let system = Staquia::alphabet();
    /// noise_seed(0); // only to show the same random digit on every run
    /// assert_eq!(system.start()?.to_string(), "mmmmmw");
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub const fn alphabet() -> Self {
        Self {
            system: NumberSystem {
                signature: Signature::new('!', 'a', 'z', 5, None),
                base: 27,
                lz: 20,
                lmax: 25,
                lthreshold: 22,
                factor: 0.15,
                noise: Noise::Low,
                lr: 1,
                lu: 19,
                forger: Forgers::Noisy,
            },
        }
    }

    /// The plain ASCII system, see [`Options::ascii`]: positions like `"PPPPP!"` (base `90`), nothing to escape, with
    /// low noise.
    ///
    /// A `const fn` with its data written by hand: it never fails, and works in a `const` or a `static`.
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::ascii();
    /// let start = system.start()?;
    /// assert!(start.to_string().starts_with("PPPPP")); // and one random digit
    /// assert!(system.next(&start)?.to_string().starts_with("PPPPQ"));
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub const fn ascii() -> Self {
        Self {
            system: NumberSystem {
                signature: Signature::new('!', '#', '~', 5, Some(&ASCII)),
                base: 90,
                lz: 20,
                lmax: 25,
                lthreshold: 22,
                factor: 0.15,
                noise: Noise::Low,
                lr: 1,
                lu: 19,
                forger: Forgers::Noisy,
            },
        }
    }

    /// The URL safe system, see [`Options::url_safe`]: positions like `"VVVVV-"` (base `64`) that need no
    /// encoding in URLs, file names or HTML ids, with low noise.
    ///
    /// A `const fn` with its data written by hand: it never fails, and works in a `const` or a `static`.
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let mut system = Staquia::url_safe();
    /// system.deterministic(); // the same positions on every run
    /// let start = system.start()?;
    /// let next = system.next(&start)?;
    /// assert_eq!(next.to_string(), "VVVVW-");
    /// // Between "Z" (digit 36) and "_" (37) there is no digit, the position gets one more
    /// let z = system.forge("VVVVZ")?;
    /// let low = system.forge("VVVV_")?;
    /// assert_eq!(system.core(&z, &low)?.to_string(), "VVVVZV");
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub const fn url_safe() -> Self {
        Self {
            system: NumberSystem {
                signature: Signature::new('-', '0', 'z', 5, Some(&URL_SAFE)),
                base: 64,
                lz: 20,
                lmax: 25,
                lthreshold: 22,
                factor: 0.15,
                noise: Noise::Low,
                lr: 1,
                lu: 19,
                forger: Forgers::Noisy,
            },
        }
    }

    /// The base 36 system, see [`Options::base36`]: positions like `"iiiii0"`, only digits and lowercase letters,
    /// with low noise.
    ///
    /// A `const fn` with its data written by hand: it never fails, and works in a `const` or a `static`.
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::base36();
    /// let start = system.start()?;
    /// assert!(start.to_string().starts_with("iiiii")); // and one random digit
    /// assert_eq!(start.len(), 6);
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub const fn base36() -> Self {
        Self {
            system: NumberSystem {
                signature: Signature::new('0', '1', 'z', 5, Some(&BASE36)),
                base: 36,
                lz: 20,
                lmax: 25,
                lthreshold: 22,
                factor: 0.15,
                noise: Noise::Low,
                lr: 1,
                lu: 19,
                forger: Forgers::Noisy,
            },
        }
    }

    /// Creates a system from a set of characters: the zero followed by every digit, sorted by their code, so its
    /// base is the number of characters. Use it when the digits are not a range, for example to leave some
    /// characters out; a set whose digits are consecutive is the same system as [`Staquia::create`] with that
    /// range, and their positions are compatible.
    ///
    /// The set is a reference to a static string, written `&"..."` (or `&CONSTANT`): positions keep only that pointer,
    /// so they stay small `Copy` values that never allocate.
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// // The digits without the vowels: "0" is the zero
    /// let system = Staquia::from_characters(&"0bcdfghjklmnpqrstvwxyz", 5, 15, 0.15)?;
    /// assert_eq!(system.base(), 22);
    /// assert_eq!(system.start()?.to_string(), "nnnnn0");
    ///
    /// // Consecutive digits: the same system as the range
    /// let range = Staquia::from_characters(&"!abcdefghijklmnopqrstuvwxyz", 5, 15, 0.15)?;
    /// assert_eq!(range, Staquia::create('!', 'a', 'z', 5, 15, 0.15)?);
    /// # Ok::<(), staquia::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`CreateError::FewCharacters`] with less than two characters, [`CreateError::Unsorted`] if they are not
    /// sorted by their code or one repeats, [`CreateError::Character`] above `U+FFFF`, and the length and threshold
    /// errors of [`Staquia::create`].
    pub const fn from_characters(
        characters: &'static &'static str,
        ln: usize,
        lz: usize,
        threshold: f64,
    ) -> Result<Self, CreateError> {
        Self::create_with_options(Options {
            characters: Some(characters),
            ln,
            lz,
            threshold,
            noise: Noise::Off,
            ..Options::default()
        })
    }
}
