//! The data of a number system (JavaScript `entities/number-system`): its characters, lengths and noise, built in
//! steps. The functions that use it live in their own modules (`forger`, `noise`, `lexicon`, `spacer`, `verifier`).

use crate::MAX_LENGTH;
use crate::enums::{Forgers, Noise};
use crate::errors::CreateError;
use crate::structs::Signature;

/// The data of a number system. Built with [`NumberSystem::new`] and the `use_*` steps, in this order: the characters
/// ([`use_characters`](Self::use_characters) or [`use_set`](Self::use_set)), the lengths
/// ([`use_lengths`](Self::use_lengths)) and the noise ([`use_noise`](Self::use_noise)). Each step validates what it
/// knows.
#[derive(Clone, Copy, Debug)]
pub(crate) struct NumberSystem {
    /// The characters and `ln`, shared with the positions of the system.
    pub(crate) signature: Signature,
    /// The base: the zero and every digit.
    pub(crate) base: i32,
    /// The max length of `Z`.
    pub(crate) lz: usize,
    /// The max length of a position, `ln + lz`.
    pub(crate) lmax: usize,
    /// The length that reaches the threshold, `ceil((1 - threshold) * lmax)`.
    pub(crate) lthreshold: usize,
    /// The threshold factor.
    pub(crate) factor: f64,
    /// The random digits at the end of every new position.
    pub(crate) noise: Noise,
    /// The number of random digits, `lr` (taken from `lz`).
    pub(crate) lr: usize,
    /// The digits of `Z` left for the order, `lu = lz - lr`.
    pub(crate) lu: usize,
    /// The forger in use: deterministic, or noisy when the system has noise.
    pub(crate) forger: Forgers,
}

/// Compares the configuration, without the forger in use (it changes while a list spaces its positions).
impl PartialEq for NumberSystem {
    fn eq(&self, other: &Self) -> bool {
        self.signature == other.signature
            && self.lz == other.lz
            && self.factor == other.factor
            && self.noise == other.noise
    }
}

impl NumberSystem {
    /// A system without characters nor lengths yet: the start of the `use_*` steps.
    pub(crate) const fn new() -> Self {
        Self {
            signature: Signature::new('!', '!', '!', 0, None),
            base: 0,
            lz: 0,
            lmax: 0,
            lthreshold: 0,
            factor: 0.0,
            noise: Noise::Off,
            lr: 0,
            lu: 0,
            forger: Forgers::Deterministic,
        }
    }

    /// The characters of a range: the `zero` and every character from `first` to `last`.
    pub(crate) const fn use_characters(
        mut self,
        zero: char,
        first: char,
        last: char,
    ) -> Result<Self, CreateError> {
        if let Err(error) = verify_characters([zero, first, last]) {
            return Err(error);
        }
        if !((zero as u32) < first as u32 && first as u32 <= last as u32) {
            return Err(CreateError::Order { zero, first, last });
        }
        // Surrogates are not characters, they can't be digits
        if (first as u32) < 0xE000 && (last as u32) >= 0xD800 {
            return Err(CreateError::Character(last));
        }
        self.signature = Signature::new(zero, first, last, self.signature.ln, None);
        self.base = last as i32 - first as i32 + 2;
        Ok(self)
    }

    /// The characters of a set: the zero followed by every digit, sorted by their code. A set whose digits are
    /// consecutive is stored as that range, so its positions are compatible with the range's.
    pub(crate) const fn use_set(mut self, set: &'static &'static str) -> Result<Self, CreateError> {
        // Read character by character without `chars()`, which can't run in a `const`
        let bytes = set.as_bytes();
        let count = count_chars(bytes);
        if count < 2 {
            return Err(CreateError::FewCharacters(count));
        }
        let (zero, mut index) = decode(bytes, 0);
        let (first, next) = decode(bytes, index);
        index = next;
        if zero as u32 >= first as u32 {
            return Err(CreateError::Unsorted(1));
        }
        let mut last = first;
        let mut consecutive = true;
        let mut offset = 2;
        while index < bytes.len() {
            let (ch, next) = decode(bytes, index);
            if ch as u32 <= last as u32 {
                return Err(CreateError::Unsorted(offset));
            }
            consecutive &= ch as u32 == last as u32 + 1;
            last = ch;
            index = next;
            offset += 1;
        }
        if let Err(error) = verify_characters([zero, first, last]) {
            return Err(error);
        }
        let stored = if consecutive { None } else { Some(set) };
        self.signature = Signature::new(zero, first, last, self.signature.ln, stored);
        self.base = match stored {
            Some(_) => count as i32,
            None => last as i32 - first as i32 + 2,
        };
        Ok(self)
    }

    /// The lengths (after the characters): `ln`, `lz` and the threshold factor, with the lengths derived from them.
    pub(crate) const fn use_lengths(
        mut self,
        ln: usize,
        lz: usize,
        threshold: f64,
    ) -> Result<Self, CreateError> {
        if ln < 1 || lz < 1 || ln + lz > MAX_LENGTH {
            return Err(CreateError::Length { ln, lz });
        }
        if !(threshold >= 0.0 && threshold <= 1.0) {
            return Err(CreateError::Threshold(threshold));
        }
        let signature = self.signature;
        self.signature = Signature::new(
            signature.zero(),
            signature.first(),
            signature.last(),
            ln as u8,
            signature.set,
        );
        self.lz = lz;
        self.lu = lz - self.lr;
        self.lmax = ln + lz;
        self.lthreshold = ceil((1.0 - threshold) * self.lmax as f64);
        self.factor = threshold;
        Ok(self)
    }

    /// The noise (after the lengths): its digits are taken from `lz`, which must leave 2 for the order. It also
    /// picks the forger: deterministic without noise, noisy with it.
    pub(crate) const fn use_noise(mut self, noise: Noise) -> Result<Self, CreateError> {
        if !matches!(noise, Noise::Off) && self.lz < noise.digits() + 2 {
            return Err(CreateError::Noise { lz: self.lz, noise });
        }
        self.noise = noise;
        self.lr = noise.digits();
        self.lu = self.lz - self.lr;
        self.noisy();
        Ok(self)
    }

    /// Uses the noisy forger when the system has noise (JavaScript `IConfigurableNoise.noisy`).
    pub(crate) const fn noisy(&mut self) {
        self.forger = if matches!(self.noise, Noise::Off) {
            Forgers::Deterministic
        } else {
            Forgers::Noisy
        };
    }

    /// Uses the deterministic forger, even when the system has noise (JavaScript
    /// `IConfigurableNoise.deterministic`).
    pub(crate) fn deterministic(&mut self) {
        self.forger = Forgers::Deterministic;
    }

    /// The length of `N`.
    pub(crate) const fn ln(&self) -> usize {
        self.signature.ln as usize
    }
}

/// The characters of a system must be up to `U+FFFF`, so every language compares them in the same order.
const fn verify_characters(characters: [char; 3]) -> Result<(), CreateError> {
    let mut i = 0;
    while i < characters.len() {
        if characters[i] as u32 > 0xFFFF {
            return Err(CreateError::Character(characters[i]));
        }
        i += 1;
    }
    Ok(())
}

/// The character that starts at `index` of a valid UTF-8 string, and the index of the next one (`str::chars` can't
/// run in a `const`).
const fn decode(bytes: &[u8], index: usize) -> (char, usize) {
    let first = bytes[index] as u32;
    let (code, length) = if first < 0x80 {
        (first, 1)
    } else if first < 0xE0 {
        ((first & 0x1F) << 6 | (bytes[index + 1] as u32 & 0x3F), 2)
    } else if first < 0xF0 {
        (
            (first & 0x0F) << 12
                | (bytes[index + 1] as u32 & 0x3F) << 6
                | (bytes[index + 2] as u32 & 0x3F),
            3,
        )
    } else {
        (
            (first & 0x07) << 18
                | (bytes[index + 1] as u32 & 0x3F) << 12
                | (bytes[index + 2] as u32 & 0x3F) << 6
                | (bytes[index + 3] as u32 & 0x3F),
            4,
        )
    };
    match char::from_u32(code) {
        Some(ch) => (ch, index + length),
        None => (char::REPLACEMENT_CHARACTER, index + length),
    }
}

/// The number of characters of a valid UTF-8 string: every byte that doesn't continue a character.
const fn count_chars(bytes: &[u8]) -> usize {
    let mut count = 0;
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] & 0xC0 != 0x80 {
            count += 1;
        }
        i += 1;
    }
    count
}

/// `f64::ceil` for a value `>= 0`, usable in a `const` (`f64::ceil` is `const` only since Rust 1.90).
const fn ceil(value: f64) -> usize {
    let truncated = value as usize;
    if (truncated as f64) < value {
        truncated + 1
    } else {
        truncated
    }
}
