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
    pub(crate) fn new() -> Self {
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
    pub(crate) fn use_characters(
        mut self,
        zero: char,
        first: char,
        last: char,
    ) -> Result<Self, CreateError> {
        verify_characters([zero, first, last])?;
        if !(zero < first && first <= last) {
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
    pub(crate) fn use_set(mut self, set: &'static &'static str) -> Result<Self, CreateError> {
        let mut chars = set.chars();
        let (Some(zero), Some(first)) = (chars.next(), chars.next()) else {
            return Err(CreateError::FewCharacters(set.chars().count()));
        };
        let mut last = first;
        let mut consecutive = true;
        if zero >= first {
            return Err(CreateError::Unsorted(1));
        }
        for (offset, ch) in chars.enumerate() {
            if ch <= last {
                return Err(CreateError::Unsorted(offset + 2));
            }
            consecutive &= ch as u32 == last as u32 + 1;
            last = ch;
        }
        verify_characters([zero, first, last])?;
        let stored = (!consecutive).then_some(set);
        self.signature = Signature::new(zero, first, last, self.signature.ln, stored);
        self.base = match stored {
            Some(set) => set.chars().count() as i32,
            None => last as i32 - first as i32 + 2,
        };
        Ok(self)
    }

    /// The lengths (after the characters): `ln`, `lz` and the threshold factor, with the lengths derived from them.
    pub(crate) fn use_lengths(
        mut self,
        ln: usize,
        lz: usize,
        threshold: f64,
    ) -> Result<Self, CreateError> {
        if ln < 1 || lz < 1 || ln + lz > MAX_LENGTH {
            return Err(CreateError::Length { ln, lz });
        }
        if !(0.0..=1.0).contains(&threshold) {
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
        self.lthreshold = ((1.0 - threshold) * self.lmax as f64).ceil() as usize;
        self.factor = threshold;
        Ok(self)
    }

    /// The noise (after the lengths): its digits are taken from `lz`, which must leave 2 for the order. It also
    /// picks the forger: deterministic without noise, noisy with it.
    pub(crate) fn use_noise(mut self, noise: Noise) -> Result<Self, CreateError> {
        if noise != Noise::Off && self.lz < noise.digits() + 2 {
            return Err(CreateError::Noise { lz: self.lz, noise });
        }
        self.noise = noise;
        self.lr = noise.digits();
        self.lu = self.lz - self.lr;
        self.noisy();
        Ok(self)
    }

    /// Uses the noisy forger when the system has noise (JavaScript `IConfigurableNoise.noisy`).
    pub(crate) fn noisy(&mut self) {
        self.forger = if self.noise == Noise::Off {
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
    pub(crate) fn ln(&self) -> usize {
        self.signature.ln as usize
    }
}

/// The characters of a system must be up to `U+FFFF`, so every language compares them in the same order.
fn verify_characters(characters: [char; 3]) -> Result<(), CreateError> {
    match characters.into_iter().find(|ch| *ch as u32 > 0xFFFF) {
        Some(ch) => Err(CreateError::Character(ch)),
        None => Ok(()),
    }
}
