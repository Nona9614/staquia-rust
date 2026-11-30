//! Other systems and the overflow and threshold checks.

use super::*;

/// Should print each system positions with its own characters.
#[test]
fn staquia_systems_independent() {
    let alphabet = Staquia::create('!', 'a', 'z', 4, 12, 0.15).unwrap();
    let digits = Staquia::create('#', '0', '9', 4, 12, 0.15).unwrap();
    let before = alphabet.start().unwrap().to_string();
    assert_system(&alphabet, ALPHABET, "alphabet");
    assert_system(&digits, DIGITS, "digits");
    // Creating more systems after must not change the previous ones
    Staquia::create('~', 'A', 'Z', 3, 8, 0.15).unwrap_err();
    let _ = Staquia::default();
    assert_system(&alphabet, ALPHABET, "alphabet");
    assert_system(&digits, DIGITS, "digits");
    assert_eq!(alphabet.start().unwrap().to_string(), before);
}

/// Should keep printing an existing position the same after creating other systems.
#[test]
fn staquia_systems_existing_position() {
    let alphabet = Staquia::create('!', 'a', 'z', 4, 12, 0.15).unwrap();
    let position = alphabet.forge("abcd").unwrap();
    let _ = Staquia::default();
    assert_eq!(position.to_string(), "abcd!");
    assert_eq!(format!("{position}"), "abcd!");
}

/// Should not modify the shared Position class. In Rust a position prints with the signature it carries,
/// so positions of different systems are the same type and never affect each other.
#[test]
fn staquia_systems_base_untouched() {
    let alphabet = Staquia::create('!', 'a', 'z', 4, 12, 0.15).unwrap();
    let digits = Staquia::create('#', '0', '9', 4, 12, 0.15).unwrap();
    let positions: [Position; 2] = [alphabet.start().unwrap(), digits.start().unwrap()];
    assert_eq!(positions.map(|p| p.to_string()), ["mmmm!", "4444#"]);
}

/// Should create positions that are instances of Position. In Rust: plain `Position` values, printed with
/// `Display` (the string is not a stored field).
#[test]
fn staquia_systems_instance_of() {
    let position: Position = system().start().unwrap();
    assert_eq!(format!("{position:?}"), "Position(\"mmmm!\")");
    assert_eq!(position.len(), 5);
}

/// Should support a custom position class shared by many systems without modifying it. In Rust: a trait
/// of your own adds methods to the positions of every system.
#[test]
fn staquia_systems_custom_position() {
    trait Custom {
        fn custom(&self) -> String;
    }
    impl Custom for Position {
        fn custom(&self) -> String {
            format!("custom {self}")
        }
    }
    let alphabet = Staquia::create('!', 'a', 'z', 4, 12, 0.15).unwrap();
    let digits = Staquia::create('#', '0', '9', 4, 12, 0.15).unwrap();
    assert_system(&alphabet, ALPHABET, "alphabet");
    assert_system(&digits, DIGITS, "digits");
    assert_eq!(alphabet.start().unwrap().custom(), "custom mmmm!");
    assert_eq!(digits.start().unwrap().custom(), "custom 4444#");
}

/// Should accept positions from another system with the same configuration.
#[test]
fn staquia_systems_same_configuration() {
    let first = Staquia::create('!', 'a', 'z', 4, 12, 0.15).unwrap();
    let second = Staquia::create('!', 'a', 'z', 4, 12, 0.15).unwrap();
    let start = first.start().unwrap();
    assert_eq!(second.next(&start).unwrap().to_string(), "mmmn!");
    assert_eq!(second.previous(&start).unwrap().to_string(), "mmml!");
    second.core(&start, &second.next(&start).unwrap()).unwrap();
    // The default system is the same configuration every time it is created
    Staquia::default()
        .next(&Staquia::default().start().unwrap())
        .unwrap();
}

/// Should reject positions from a system with a different configuration.
#[test]
fn staquia_systems_mismatch() {
    let alphabet = Staquia::create('!', 'a', 'z', 4, 12, 0.15).unwrap();
    let digits = Staquia::create('#', '0', '9', 4, 12, 0.15).unwrap();
    let longer = Staquia::create('!', 'a', 'z', 5, 12, 0.15).unwrap();
    let own = alphabet.start().unwrap();
    let foreign = digits.start().unwrap();
    assert_mismatch(alphabet.next(&foreign), "next");
    assert_mismatch(alphabet.previous(&foreign), "previous");
    assert_mismatch(alphabet.core(&own, &foreign), "core(own, foreign)");
    assert_mismatch(alphabet.core(&foreign, &own), "core(foreign, own)");
    // The same characters with a different `n` length give the digits another meaning
    assert_mismatch(longer.next(&own), "next with a different n length");
}

/// Should agree with the errors returned by forge at every length boundary. The overflowing position is
/// taken from the error.
#[test]
fn staquia_sync_checks_agree_with_errors() {
    let system = system();
    for length in [13, 14, 15, 16, 17] {
        let string = format!("mmmm{}", "a".repeat(length - 4));
        match system.forge(&string) {
            Ok(position) => {
                assert!(
                    !system.has_overflow(&position),
                    "hasOverflow with the length {length}."
                );
                assert!(
                    !system.is_threshold_reached(&position),
                    "isThresholdReached with the length {length}."
                );
            }
            Err(PositionError::ThresholdReached { position, .. }) => {
                assert!(
                    !system.has_overflow(&position),
                    "hasOverflow with the length {length}."
                );
                assert!(
                    system.is_threshold_reached(&position),
                    "isThresholdReached with the length {length}."
                );
            }
            Err(PositionError::Overflow {
                position,
                length: overflow,
                limit,
            }) => {
                assert_eq!((overflow, limit), (length, 16), "The length {length}.");
                assert_eq!(position.to_string(), string);
                assert!(
                    system.has_overflow(&position),
                    "hasOverflow with the length {length}."
                );
            }
            Err(error) => panic!("{error}"),
        }
    }
}

/// Should not consider a position with the max length an overflow.
#[test]
fn staquia_sync_checks_max_length() {
    let system = system();
    let error = system
        .forge(&format!("mmmm{}", "a".repeat(12)))
        .unwrap_err();
    let PositionError::ThresholdReached { position, .. } = error else {
        panic!("A position with the length lmax only reaches the threshold, got '{error}'.")
    };
    assert!(!system.has_overflow(&position));
    assert!(system.is_threshold_reached(&position));
}

/// Should measure the length like the functions that create the positions.
#[test]
fn staquia_sync_checks_measure_like_creation() {
    // lmax = 6 and lϰ = 6: "mmmmm!" is created as 5 digits, the zero that completes it doesn't count
    let tight = Staquia::create('!', 'a', 'z', 5, 1, 0.0).unwrap();
    let start = tight.start().expect("created without a threshold error");
    assert_eq!(start.to_string(), "mmmmm!");
    assert!(!tight.is_threshold_reached(&start));
    assert!(!tight.has_overflow(&start));

    // lϰ = 3: "ab" has 2 characters, below the threshold
    let half = Staquia::create('!', 'a', 'z', 5, 1, 0.5).unwrap();
    let short = half.forge("ab").expect("forged without a threshold error");
    assert_eq!(short.to_string(), "ab!!!!");
    assert!(!half.is_threshold_reached(&short));

    // The start position (5 digits) reaches it, and the check agrees with the error
    let Err(PositionError::ThresholdReached { position, .. }) = half.start() else {
        panic!("The start position reaches the threshold.")
    };
    assert!(half.is_threshold_reached(&position));
}
