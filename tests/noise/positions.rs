//! The noisy positions of a system: levels, seeds and switching the noise.

use super::*;

/// Should create the same positions as before without noise.
#[test]
fn noise_off() {
    let system = alphabet(Noise::Off);
    assert_eq!(system.noise(), Noise::Off);
    let start = system.start().unwrap();
    assert_eq!(start.to_string(), "mmmmm!");
    let next = system.next(&start).unwrap();
    assert_eq!(next.to_string(), "mmmmn!");
    assert_eq!(system.core(&start, &next).unwrap().to_string(), "mmmmmn");
}

/// Should use low noise in the presets and the default system, and none in `create` (Rust only).
#[test]
fn noise_defaults() {
    assert_eq!(Staquia::default().noise(), Noise::Low);
    assert_eq!(Staquia::alphabet().noise(), Noise::Low);
    assert_eq!(Staquia::ascii().noise(), Noise::Low);
    assert_eq!(Staquia::url_safe().noise(), Noise::Low);
    assert_eq!(Staquia::base36().noise(), Noise::Low);
    let created = Staquia::create('!', 'a', 'z', 5, 15, 0.15).unwrap();
    assert_eq!(created.noise(), Noise::Off);
}

/// Should end the stacked positions with the random digits.
#[test]
fn noise_stack() {
    // SplitMix64 from the seed 0 draws 0.8833…, 0.4315… and 0.0264…: the last random digit is 1 + floor(x × 26)
    noise_seed(0);
    let low = alphabet(Noise::Low);
    assert_eq!(low.noise(), Noise::Low);
    let start = low.start().unwrap();
    assert_eq!(start.to_string(), "mmmmmw");
    assert_eq!(low.next(&start).unwrap().to_string(), "mmmmnl");
    assert_eq!(low.previous(&start).unwrap().to_string(), "mmmmla");

    // The first random digit is floor(x × 27) and can be the zero, only the last one can't
    noise_seed(0);
    assert_eq!(
        alphabet(Noise::High).start().unwrap().to_string(),
        "mmmmmwl"
    );
}

/// Should repeat the same positions with the same seed.
#[test]
fn noise_seed_repeats() {
    let positions = || {
        let system = alphabet(Noise::High);
        let start = system.start().unwrap();
        let next = system.next(&start).unwrap();
        let core = system.core(&start, &next).unwrap();
        [start, next, core].map(|position| position.to_string())
    };
    noise_seed(42);
    let first = positions();
    noise_seed(42);
    assert_eq!(positions(), first);
    noise_seed(43);
    assert_ne!(positions(), first);
}

/// Should give every thread its own seed (Rust only).
#[test]
fn noise_threads_differ() {
    let draw = || {
        std::thread::spawn(|| {
            let system = alphabet(Noise::High);
            (0..8)
                .map(|_| system.start().unwrap().to_string())
                .collect::<Vec<_>>()
        })
        .join()
        .unwrap()
    };
    assert_ne!(draw(), draw());
}

/// Should only add the random digits to Z: N is the exact one.
#[test]
fn noise_keeps_n() {
    let exact = alphabet(Noise::Off);
    noise_seed(12);
    let noisy = alphabet(Noise::High);
    let mut reference = exact.start().unwrap();
    for _ in 0..20 {
        let position = noisy.next(&reference).unwrap().to_string();
        let expected = exact.next(&reference).unwrap();
        assert_eq!(position[..5], expected.to_string()[..5]);
        assert_eq!(position.len(), 7);
        reference = expected;
    }
}

/// Should switch the noise off and on again.
#[test]
fn noise_switch() {
    noise_seed(0);
    let mut system = alphabet(Noise::High);
    system.deterministic();
    assert_eq!(system.start().unwrap().to_string(), "mmmmm!");
    system.noisy();
    assert_eq!(system.start().unwrap().to_string(), "mmmmmwl");

    // Without noise, `noisy` changes nothing
    let mut exact = alphabet(Noise::Off);
    exact.noisy();
    assert_eq!(exact.start().unwrap().to_string(), "mmmmm!");
}

/// Should never end a position with the zero.
#[test]
fn noise_last_digit() {
    noise_seed(5);
    let system = alphabet(Noise::High);
    let mut zero_first = 0;
    for _ in 0..3000 {
        let start = system.start().unwrap().to_string();
        assert!(
            !start.ends_with('!'),
            "{start:?} must not end with the zero"
        );
        if start.as_bytes()[5] == b'!' {
            zero_first += 1;
        }
    }
    // The first random digit can be the zero (about 1 in 27)
    assert!(zero_first > 0, "The first random digit was never the zero.");
}

/// Should reject a noise that doesn't leave 2 digits of `lz` for the order (Rust only: JavaScript doesn't
/// validate the configuration).
#[test]
fn noise_needs_room_in_lz() {
    let options = |lz, noise| Options {
        lz,
        noise,
        ..Options::alphabet()
    };
    assert_eq!(
        Staquia::create_with_options(options(3, Noise::High)),
        Err(CreateError::Noise {
            lz: 3,
            noise: Noise::High
        })
    );
    assert!(Staquia::create_with_options(options(4, Noise::High)).is_ok());
    assert!(Staquia::create_with_options(options(3, Noise::Low)).is_ok());
    assert!(Staquia::create_with_options(options(1, Noise::Off)).is_ok());
}

/// Should compare systems by their configuration, not by the forger in use (Rust only).
#[test]
fn noise_systems_compare_without_the_forger() {
    let mut system = alphabet(Noise::High);
    system.deterministic();
    assert_eq!(system, alphabet(Noise::High));
    assert_ne!(alphabet(Noise::High), alphabet(Noise::Low));
}
