//! next, previous and the edges of N.

use super::*;

/// Should generate strictly increasing positions with next.
#[test]
fn staquia_next_is_increasing() {
    let system = system();
    let mut position = system.start().unwrap();
    for _ in 0..100 {
        let next = system.next(&position).unwrap();
        assert_before(&position, &next);
        position = next;
    }
}

/// Should generate strictly decreasing positions with previous.
#[test]
fn staquia_previous_is_decreasing() {
    let system = system();
    let mut position = system.start().unwrap();
    for _ in 0..100 {
        let previous = system.previous(&position).unwrap();
        assert_before(&previous, &position);
        position = previous;
    }
}

/// Should return to the same position when going next and then previous.
#[test]
fn staquia_next_previous_round_trip() {
    let system = system();
    let start = system.start().unwrap();
    assert_eq!(
        system.previous(&system.next(&start).unwrap()).unwrap(),
        start
    );
    assert_eq!(
        system.next(&system.previous(&start).unwrap()).unwrap(),
        start
    );
}

/// Should keep the leading zeroes of N when going next.
#[test]
fn staquia_next_keeps_leading_zeroes() {
    let system = system();
    let next = |s: &str| system.next(&forge(s)).unwrap().to_string();
    assert_eq!(next("!!!a"), "!!!b!");
    assert_eq!(next("!!ab"), "!!ac!");
    assert_eq!(next("!!!z"), "!!a!!");
    assert_eq!(next("!abc"), "!abd!");
}

/// Should keep the leading zeroes of N when going previous.
#[test]
fn staquia_previous_keeps_leading_zeroes() {
    let system = system();
    let previous = |s: &str| system.previous(&forge(s)).unwrap().to_string();
    assert_eq!(previous("!!ab"), "!!aa!");
    assert_eq!(previous("!!a!"), "!!!z!");
    assert_eq!(previous("!!!b"), "!!!a!");
    assert_eq!(previous("a!!!"), "!zzz!");
}

/// Should reach the last and first values of N without errors.
#[test]
fn staquia_n_edges_reachable() {
    let system = system();
    assert_eq!(system.next(&forge("zzzy")).unwrap().to_string(), "zzzz!");
    assert_eq!(
        system.previous(&forge("!!!a")).unwrap().to_string(),
        "!!!!!"
    );
}

/// Should fail with an overflow when going next from the last value of N.
#[test]
fn staquia_next_overflow() {
    let system = system();
    assert_overflow(system.next(&forge("zzzz")), "next('zzzz')");
    assert_overflow(system.next(&forge("zzzzm")), "next('zzzzm')");
}

/// Should fail with an overflow when going previous from the first value of N.
#[test]
fn staquia_previous_overflow() {
    let system = system();
    assert_overflow(system.previous(&forge("!!!!")), "previous('!!!!')");
    assert_overflow(system.previous(&forge("!!!!a")), "previous('!!!!a')");
}

/// Should never wrap around when walking next until the end of N.
#[test]
fn staquia_next_walk_to_end() {
    let system = system();
    let mut position = forge("zzyr");
    for _ in 0..100 {
        match system.next(&position) {
            Ok(next) => {
                assert_before(&position, &next);
                position = next;
            }
            Err(error) => {
                assert!(
                    error.is_overflow(),
                    "next('{position}') must fail with an overflow."
                );
                assert_eq!(
                    position.to_string(),
                    "zzzz!",
                    "The overflow must happen only at the last value of N."
                );
                return;
            }
        }
    }
    panic!("The end of N was never reached.");
}

/// Should never wrap around when walking previous until the start of N.
#[test]
fn staquia_previous_walk_to_start() {
    let system = system();
    let mut position = forge("!!ah");
    for _ in 0..100 {
        match system.previous(&position) {
            Ok(previous) => {
                assert_before(&previous, &position);
                position = previous;
            }
            Err(error) => {
                assert!(
                    error.is_overflow(),
                    "previous('{position}') must fail with an overflow."
                );
                assert_eq!(
                    position.to_string(),
                    "!!!!!",
                    "The overflow must happen only at the first value of N."
                );
                return;
            }
        }
    }
    panic!("The start of N was never reached.");
}
