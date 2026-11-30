//! The random digits of the noise: SplitMix64, the same generator as the JavaScript library, one state per
//! thread. Each thread is seeded once from the operating system (the standard library's `RandomState` keys), so
//! every process and every thread draws its own digits, and [`noise_seed`] replaces the seed.

use core::cell::Cell;
use std::hash::{BuildHasher, RandomState};

/// The increment of SplitMix64 (the golden ratio).
const GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;
/// The first multiplier of the SplitMix64 mix.
const MIX_1: u64 = 0xBF58_476D_1CE4_E5B9;
/// The second multiplier of the SplitMix64 mix.
const MIX_2: u64 = 0x94D0_49BB_1331_11EB;

thread_local! {
    /// The SplitMix64 state of this thread, seeded from the operating system when the thread first uses it.
    static STATE: Cell<u64> = Cell::new(default_seed());
}

/// The seed when none was given: the standard library's `RandomState` keys come from the operating system, once
/// per thread.
fn default_seed() -> u64 {
    RandomState::new().hash_one(0x5EED_u64)
}

/// Seeds the noise of the current thread, so the random digits are the same on every run with the same seed (the
/// JavaScript `noiseSeed` gives the same digits).
///
/// You never need it on a system with an operating system: every thread is seeded from it at start. Use it in tests,
/// or on WebAssembly in a browser, with a seed from `crypto.getRandomValues`. Never give every client the same seed
/// (a constant or the clock), or they all draw the same digits and collide again.
///
/// ```
/// use staquia::{Noise, Options, Staquia, noise_seed};
///
/// let system = Staquia::create_with_options(Options { noise: Noise::Low, ..Options::alphabet() })?;
///
/// noise_seed(0);
/// let first = system.start()?;
/// noise_seed(0);
/// assert_eq!(system.start()?, first);
/// assert_eq!(first.to_string(), "mmmmmw"); // the same position as JavaScript after `noiseSeed(0)`
/// # Ok::<(), staquia::Error>(())
/// ```
pub fn noise_seed(seed: u64) {
    STATE.with(|state| state.set(seed));
}

/// The next number of the noise of this thread: from `0` (included) to `1` (excluded).
pub(crate) fn random() -> f64 {
    STATE.with(|state| {
        let mut z = state.get().wrapping_add(GAMMA);
        state.set(z);
        z = (z ^ (z >> 30)).wrapping_mul(MIX_1);
        z = (z ^ (z >> 27)).wrapping_mul(MIX_2);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    })
}
