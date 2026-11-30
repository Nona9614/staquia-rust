//! The noise: the port of the JavaScript `noise.spec.ts` (same names), plus the Rust-only validation.

use staquia::{
    CreateError, Item, LexicalList, Noise, Options, Position, PositionError, Staquia, noise_seed,
};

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

/// A system of a preset with this noise.
fn with(options: Options, noise: Noise) -> Staquia {
    Staquia::create_with_options(Options { noise, ..options }).unwrap()
}

fn alphabet(noise: Noise) -> Staquia {
    with(Options::alphabet(), noise)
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

/// Should keep the noise on after spacing the positions again.
#[test]
fn noise_after_rebalance() {
    let mut list = LexicalList::new(alphabet(Noise::High));
    for id in 1..=3 {
        list.push(value(id)).unwrap();
    }
    list.rebalance().unwrap();
    // N after "mmmmo!" and two random digits
    let pushed = list.push(value(4)).unwrap().position().to_string();
    assert_eq!(&pushed[..5], "mmmmp");
    assert_eq!(pushed.len(), 7);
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

/// Should create the cores strictly between both positions as strings.
#[test]
fn noise_core_between() {
    noise_seed(7);
    let system = alphabet(Noise::High);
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
    noise_seed(1);
    let mut client_a = LexicalList::new(alphabet(Noise::High));
    let mut client_b = LexicalList::new(alphabet(Noise::High));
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
    noise_seed(3);
    let systems = [
        alphabet(Noise::Low),
        alphabet(Noise::High),
        with(Options::default(), Noise::High),
        with(Options::base36(), Noise::High),
        with(Options::ascii(), Noise::High),
    ];
    for system in systems {
        let mut list = LexicalList::new(system);
        // A fresh generator for the operations of each system, like `operations(9)` in JavaScript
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

/// A seeded generator for the operations of a test (mulberry32), not for the noise.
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
    noise_seed(11);
    let system = with(
        Options {
            ln: 2,
            lz: 4,
            threshold: 0.0,
            ..Options::alphabet()
        },
        Noise::High,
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
    let mut list = LexicalList::new(alphabet(Noise::High));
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

/// Should compare systems by their configuration, not by the forger in use (Rust only).
#[test]
fn noise_systems_compare_without_the_forger() {
    let mut system = alphabet(Noise::High);
    system.deterministic();
    assert_eq!(system, alphabet(Noise::High));
    assert_ne!(alphabet(Noise::High), alphabet(Noise::Low));
}
