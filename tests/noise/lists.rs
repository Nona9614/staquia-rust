//! Noisy lists: order, concurrent moves, collision risk and deterministic spacing.

use super::*;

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
