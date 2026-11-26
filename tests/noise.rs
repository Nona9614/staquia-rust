//! The noise: the port of the JavaScript `noise.spec.ts` (same names), plus the Rust-only validation.

use std::cell::RefCell;
use std::collections::HashMap;

use staquia::{CreateError, Item, LexicalList, Noise, Options, Position, PositionError, Staquia};

#[derive(Debug)]
struct Value {
    id: u32,
    position: String,
}

impl Item for Value {
    type Id = u32;
    fn id(&self) -> &u32 {
        &self.id
    }
    fn position(&self) -> &str {
        &self.position
    }
    fn set_position(&mut self, position: &Position) {
        self.position = position.to_string();
    }
}

fn value(id: u32) -> Value {
    Value {
        id,
        position: String::new(),
    }
}

fn stored(id: u32, position: &str) -> Value {
    Value {
        id,
        position: position.to_owned(),
    }
}

thread_local! {
    static SEEDS: RefCell<HashMap<u32, u32>> = RefCell::new(HashMap::new());
}

/// A seeded generator (mulberry32, the same as the JavaScript tests), one state per `SEED`.
fn seeded<const SEED: u32>() -> f64 {
    SEEDS.with(|seeds| {
        let mut seeds = seeds.borrow_mut();
        let seed = seeds.entry(SEED).or_insert(SEED);
        let state = seed.wrapping_add(0x6d2b_79f5);
        *seed = state;
        let mut t = (state ^ (state >> 15)).wrapping_mul(1 | state);
        t = (t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t))) ^ t;
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    })
}

fn alphabet(noise: Noise, random: fn() -> f64) -> Staquia {
    Staquia::create_with_options(Options {
        noise,
        random,
        ..Options::alphabet()
    })
    .unwrap()
}

fn with(options: Options, noise: Noise, random: fn() -> f64) -> Staquia {
    Staquia::create_with_options(Options {
        noise,
        random,
        ..options
    })
    .unwrap()
}

fn strings(list: &LexicalList<Value>) -> Vec<String> {
    list.iter()
        .map(|item| item.position().to_string())
        .collect()
}

/// The positions of a list are strictly increasing as plain strings, like a database with a binary collation.
fn assert_string_order(list: &LexicalList<Value>) {
    let strings = strings(list);
    for pair in strings.windows(2) {
        assert!(
            pair[0].as_bytes() < pair[1].as_bytes(),
            "{:?} must be less than {:?} as bytes",
            pair[0],
            pair[1]
        );
    }
}

/// Should create the same positions as before without noise.
#[test]
fn noise_off() {
    let system = Staquia::alphabet();
    assert_eq!(system.noise(), Noise::Off);
    let start = system.start().unwrap();
    assert_eq!(start.to_string(), "mmmmm!");
    let next = system.next(&start).unwrap();
    assert_eq!(next.to_string(), "mmmmn!");
    assert_eq!(system.core(&start, &next).unwrap().to_string(), "mmmmmn");
}

/// Should end the stacked positions with the random digits.
#[test]
fn noise_stack() {
    let low = alphabet(Noise::Low, || 0.5);
    assert_eq!(low.noise(), Noise::Low);
    let start = low.start().unwrap();
    assert_eq!(start.to_string(), "mmmmmn");
    assert_eq!(low.next(&start).unwrap().to_string(), "mmmmnn");
    assert_eq!(low.previous(&start).unwrap().to_string(), "mmmmln");

    let high = alphabet(Noise::High, || 0.5);
    // 13 ("m") of 27, then 1 + 13 ("n") of the 26 non zero digits
    assert_eq!(high.start().unwrap().to_string(), "mmmmmmn");
}

/// Should never end a position with the zero.
#[test]
fn noise_last_digit() {
    assert_eq!(
        alphabet(Noise::High, || 0.0).start().unwrap().to_string(),
        "mmmmm!a"
    );
    let one = alphabet(Noise::High, || 0.999_999_999_999_999_9);
    assert_eq!(one.start().unwrap().to_string(), "mmmmmzz");
}

/// Should create the cores strictly between both positions as strings.
#[test]
fn noise_core_between() {
    let system = alphabet(Noise::High, seeded::<7>);
    let pairs = [
        ("mmmmm", "mmmmn"),
        ("mmmmm", "mmmmmab"),
        ("mmmmmzz", "mmmmn"),
        ("a", "b"),
        ("mmmmmb", "mmmmmc"),
    ];
    for (a, b) in pairs {
        let low = system.forge(a).unwrap();
        let high = system.forge(b).unwrap();
        for _ in 0..200 {
            let core = system.core(&low, &high).unwrap().to_string();
            let (low, high) = (low.to_string(), high.to_string());
            assert!(
                low < core && core < high,
                "{core:?} must be between {low:?} and {high:?}"
            );
            assert!(!core.ends_with('!'), "{core:?} must not end with the zero");
        }
    }
}

/// Should give two clients moving into the same gap different positions.
#[test]
fn noise_concurrent_moves() {
    let rows = || {
        vec![
            stored(1, "mmmmm!"),
            stored(2, "mmmmn!"),
            stored(3, "mmmmo!"),
            stored(4, "mmmmp!"),
        ]
    };
    let mut client_a = LexicalList::new(alphabet(Noise::High, seeded::<1>));
    let mut client_b = LexicalList::new(alphabet(Noise::High, seeded::<2>));
    client_a.set(rows()).unwrap();
    client_b.set(rows()).unwrap();
    // Both move an item between 1 and 2 at the same time
    let third = client_a
        .move_to(&3, Some(&1), Some(&2))
        .unwrap()
        .value()
        .position
        .clone();
    let fourth = client_b
        .move_to(&4, Some(&1), Some(&2))
        .unwrap()
        .value()
        .position
        .clone();
    assert_ne!(third, fourth);

    // The database merges both writes: the rows sorted as strings are a valid list
    let mut merged = vec![
        stored(1, "mmmmm!"),
        stored(2, "mmmmn!"),
        stored(3, &third),
        stored(4, &fourth),
    ];
    merged.sort_by(|x, y| x.position.as_bytes().cmp(y.position.as_bytes()));
    let mut list = LexicalList::new(Staquia::alphabet());
    list.set(merged).unwrap();
    let order: Vec<u32> = list.iter().map(|item| item.value().id).collect();
    assert_eq!(order[0], 1);
    assert_eq!(order[3], 2);
}

/// Should keep the order of the strings after many noisy operations.
#[test]
fn noise_list_order() {
    let systems = [
        alphabet(Noise::Low, seeded::<3>),
        alphabet(Noise::High, seeded::<4>),
        with(Options::default(), Noise::High, seeded::<5>),
        with(Options::base36(), Noise::High, seeded::<6>),
        with(Options::ascii(), Noise::High, seeded::<8>),
    ];
    for system in systems {
        let mut list = LexicalList::new(system);
        // A fresh generator for the operations of each system, like `seeded(9)` in JavaScript
        let mut random = Mulberry(9);
        let mut counter = 1;
        for _ in 0..10 {
            list.push(value(counter)).unwrap();
            counter += 1;
        }
        let mut anchor = 1;
        for _ in 0..600 {
            let ids: Vec<u32> = list.iter().map(|item| item.value().id).collect();
            if random.next() < 0.1 {
                if random.next() < 0.5 {
                    list.push(value(counter)).unwrap();
                } else {
                    list.unshift(value(counter)).unwrap();
                }
                counter += 1;
            } else {
                let id = ids[(random.next() * ids.len() as f64) as usize];
                if id == anchor {
                    continue;
                }
                let rest: Vec<u32> = ids.iter().copied().filter(|x| *x != id).collect();
                let index = rest.iter().position(|x| *x == anchor).unwrap() + 1;
                let next = rest.get(index);
                if list.move_to(&id, Some(&anchor), next).is_ok() {
                    anchor = id;
                } else {
                    list.repair(&anchor).unwrap();
                }
            }
            assert_string_order(&list);
        }
    }
}

/// A seeded generator with its own state, for the operations of a test.
struct Mulberry(u32);

impl Mulberry {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let state = self.0;
        let mut t = (state ^ (state >> 15)).wrapping_mul(1 | state);
        t = (t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t))) ^ t;
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// Should return a collision risk when the random digits don't fit whole.
#[test]
fn noise_collision_risk() {
    let system = with(
        Options {
            zero: '!',
            first: 'a',
            last: 'z',
            characters: None,
            ln: 2,
            lz: 4,
            threshold: 0.0,
            ..Options::default()
        },
        Noise::High,
        seeded::<11>,
    );
    let low = system.start().unwrap();
    let mut high = system.next(&low).unwrap();
    let mut seen = Vec::new();
    for _ in 0..40 {
        let position = match system.core(&low, &high) {
            Ok(position) => position,
            Err(PositionError::CollisionRisk { position, random }) => {
                assert!(random < 2);
                seen.push(random);
                position
            }
            Err(PositionError::ThresholdReached { position, .. }) => position,
            Err(error) if error.is_overflow() => break,
            Err(error) => panic!("{error}"),
        };
        assert!(low < position && position < high);
        assert!(low.to_string() < position.to_string() && position.to_string() < high.to_string());
        high = position;
    }
    assert!(!seen.is_empty(), "A collision risk was never returned.");
}

/// Should space the positions again without noise.
#[test]
fn noise_rebalance() {
    let mut list = LexicalList::new(alphabet(Noise::High, staquia::default_random));
    for id in 1..=3 {
        list.push(value(id)).unwrap();
    }
    assert_eq!(list.first().unwrap().position().len(), 7);
    list.rebalance().unwrap();
    assert_eq!(strings(&list), ["mmmmm!", "mmmmn!", "mmmmo!"]);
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

/// Should not compare the random source when comparing systems (Rust only).
#[test]
fn noise_systems_compare_without_the_random_source() {
    assert_eq!(
        alphabet(Noise::High, seeded::<1>),
        alphabet(Noise::High, staquia::default_random)
    );
    assert_ne!(
        alphabet(Noise::High, seeded::<1>),
        alphabet(Noise::Low, seeded::<1>)
    );
}
