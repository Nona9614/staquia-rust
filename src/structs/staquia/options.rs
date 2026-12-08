//! The configuration of a system.

use crate::enums::Noise;

/// The configuration of a [`Staquia`](crate::Staquia) system, for [`Staquia::create_with_options`](crate::Staquia::create_with_options).
///
/// Its [`Default`] is the default system, so only the fields that change need to be written.
///
/// # Example
///
/// ```
/// use staquia::{Noise, Options, Staquia};
///
/// // The default characters with a longer `N` section and without noise
/// let system = Staquia::create_with_options(Options { ln: 6, noise: Noise::Off, ..Options::default() })?;
/// assert_eq!(system.start()?.to_string(), "ʰʰʰʰʰʰ!");
/// # Ok::<(), staquia::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    /// The character of the zero digit.
    pub zero: char,
    /// The character of the first digit (`1`).
    pub first: char,
    /// The character of the last digit (`base - 1`).
    pub last: char,
    /// The characters of the system when its digits are not a range: the zero followed by every digit, sorted by
    /// their code (`"-0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ_abcdefghijklmnopqrstuvwxyz"` for [`Options::url_safe`]).
    /// When it is set, `zero`, `first` and `last` are ignored. `None` uses the range from `first` to `last`.
    ///
    /// It is a reference to a static string (`Some(&"...")`, or `Some(&CONSTANT)`): positions keep that one pointer
    /// instead of a copy of the characters, so they stay small `Copy` values that never allocate.
    pub characters: Option<&'static &'static str>,
    /// The fixed length of the `N` section, used to stack items without making positions longer.
    pub ln: usize,
    /// The max length of the `Z` section, used when items are moved between two others.
    pub lz: usize,
    /// A factor from `0` to `1`: the threshold is reached at the length `ceil((1 - threshold) * (ln + lz))`.
    pub threshold: f64,
    /// How many random digits end every new position, see [`Noise`]. They are taken from `lz`, which must leave
    /// at least 2 digits for the order (`lz >= noise.digits() + 2`). `Noise::Low` in the default system and the
    /// presets; [`Staquia::create`](crate::Staquia::create) uses `Noise::Off`.
    pub noise: Noise,
}

impl Default for Options {
    /// The default system: the zero `!`, the digits from `°` (`U+00B0`) to `ұ` (`U+04B1`), a base `1027`
    /// system, with `ln = 5`, `lz = 20`, a threshold of `0.15` and low noise.
    fn default() -> Self {
        Options::default()
    }
}

/// The characters of [`Options::ascii`]: `!` as the zero and every printable ASCII character from `#` to `~` except
/// `'`, `\` and `` ` `` (base `90`), so positions never need escaping in JSON, SQL literals, strings or logs.
pub(crate) const ASCII: &str =
    "!#$%&()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[]^_abcdefghijklmnopqrstuvwxyz{|}~";
/// The characters of [`Options::url_safe`]: the URL safe base64 characters sorted by their code, `-` as the zero.
pub(crate) const URL_SAFE: &str =
    "-0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ_abcdefghijklmnopqrstuvwxyz";
/// The characters of [`Options::base36`]: `0` as the zero, the digits and the lowercase letters.
pub(crate) const BASE36: &str = "0123456789abcdefghijklmnopqrstuvwxyz";

impl Options {
    /// The default system: the zero `!`, the digits from `°` (`U+00B0`) to `ұ` (`U+04B1`), a base `1027`
    /// system, with `ln = 5`, `lz = 20`, a threshold of `0.15` and low noise. The same as the `Default` trait, as a
    /// `const fn`: usable in a `const` or a `static`, and in [`staquia!`](crate::staquia!).
    ///
    /// ```
    /// use staquia::{Options, staquia, Staquia};
    ///
    /// static WIDER: Staquia = staquia!(Options { ln: 8, ..Options::default() });
    /// assert_eq!(WIDER.ln(), 8);
    /// ```
    #[allow(clippy::should_implement_trait)]
    pub const fn default() -> Self {
        Self {
            zero: '!',
            first: '\u{00B0}',
            last: '\u{04B1}',
            characters: None,
            ln: 5,
            lz: 20,
            threshold: 0.15,
            noise: Noise::Low,
        }
    }

    /// The options of a preset: its characters with the default lengths (`ln = 5`, `lz = 20`, threshold `0.15`) and
    /// low noise.
    const fn preset(
        zero: char,
        first: char,
        last: char,
        characters: Option<&'static &'static str>,
    ) -> Self {
        Self {
            zero,
            first,
            last,
            characters,
            ln: 5,
            lz: 20,
            threshold: 0.15,
            noise: Noise::Low,
        }
    }

    /// The alphabet: `!` as the zero and the lowercase letters from `a` to `z` (base `27`). Readable positions,
    /// safe in URLs, the system of every example of the documentation.
    ///
    /// ```
    /// use staquia::{Noise, Options, Staquia};
    ///
    /// // `N` and one random digit
    /// let system = Staquia::create_with_options(Options::alphabet())?;
    /// assert!(system.start()?.to_string().starts_with("mmmmm"));
    ///
    /// // A longer `N` section, the same characters, no noise
    /// let longer = Staquia::create_with_options(Options { ln: 6, noise: Noise::Off, ..Options::alphabet() })?;
    /// assert_eq!(longer.start()?.to_string(), "mmmmmm!");
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub const fn alphabet() -> Self {
        Self::preset('!', 'a', 'z', None)
    }

    /// Plain ASCII: `!` as the zero and every printable character from `#` to `~` except `'`, `\` and `` ` ``
    /// (base `90`). The most compact choice per byte, and nothing to escape in JSON, SQL literals or logs.
    ///
    /// ```
    /// use staquia::{Noise, Options, Staquia};
    ///
    /// let system = Staquia::create_with_options(Options { noise: Noise::Off, ..Options::ascii() })?;
    /// assert_eq!(system.base(), 90);
    /// assert_eq!(system.start()?.to_string(), "PPPPP!");
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub const fn ascii() -> Self {
        Self::preset('!', '#', '~', Some(&ASCII))
    }

    /// URL safe: the characters of URL safe base64 (`-`, `0`-`9`, `A`-`Z`, `_`, `a`-`z`) sorted by their code, `-`
    /// as the zero (base `64`). Positions go in URLs, file names and HTML ids without any encoding.
    ///
    /// The characters are not in the base64 order: positions are sort keys, not encoded data, so they keep the
    /// order a database compares them in.
    ///
    /// ```
    /// use staquia::{Noise, Options, Staquia};
    ///
    /// let system = Staquia::create_with_options(Options { noise: Noise::Off, ..Options::url_safe() })?;
    /// assert_eq!(system.base(), 64);
    /// assert_eq!(system.start()?.to_string(), "VVVVV-");
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub const fn url_safe() -> Self {
        Self::preset('-', '0', 'z', Some(&URL_SAFE))
    }

    /// Base 36: `0` as the zero, the digits `1`-`9` and the lowercase letters (base `36`). Safe with case
    /// insensitive collations (the MySQL default) and where keys must be alphanumeric.
    ///
    /// ```
    /// use staquia::{Noise, Options, Staquia};
    ///
    /// let system = Staquia::create_with_options(Options { noise: Noise::Off, ..Options::base36() })?;
    /// assert_eq!(system.base(), 36);
    /// assert_eq!(system.start()?.to_string(), "iiiii0");
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub const fn base36() -> Self {
        Self::preset('0', '1', 'z', Some(&BASE36))
    }
}
