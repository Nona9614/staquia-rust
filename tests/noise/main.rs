//! The noise: the port of the JavaScript `noise.spec.ts` (same names), plus the Rust-only validation.

mod lists;
mod positions;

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
