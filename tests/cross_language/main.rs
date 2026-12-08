//! Replays the operations recorded with the JavaScript library (`tests/fixtures/generate.ts`) and asserts
//! that Rust creates the same positions and the same list states.

mod lists;
mod noise;
mod positions;

use staquia::{Item, LexicalError, LexicalList, Noise, Options, Position, PositionError, Staquia};

/// The range systems of the fixtures, by index (the same as `SYSTEMS` in `generate.ts`); 7 to 10 are sets, see `system`.
const SYSTEMS: [(char, char, char, usize, usize, f64); 7] = [
    ('!', 'a', 'z', 5, 15, 0.15),
    ('!', 'a', 'z', 4, 12, 0.15),
    ('!', '\u{00B0}', '\u{04B1}', 5, 15, 0.15),
    ('!', 'a', 'z', 2, 3, 0.15),
    ('0', '1', '9', 3, 6, 0.3),
    ('!', 'a', 'c', 3, 8, 0.1),
    ('!', 'a', 'z', 1, 31, 0.0),
];

/// A preset without noise.
fn deterministic(options: Options) -> Staquia {
    Staquia::create_with_options(Options {
        noise: Noise::Off,
        ..options
    })
    .expect("valid system")
}

fn system(index: &str) -> Staquia {
    match index.parse::<usize>().expect("system index") {
        // The presets with sets (without their low noise, like `generate.ts`), and a short custom set
        7 => deterministic(Options::ascii()),
        8 => deterministic(Options::url_safe()),
        9 => deterministic(Options::base36()),
        10 => Staquia::from_characters(&"0bcdfghjklmnpqrstvwxyz", 3, 8, 0.1).expect("valid system"),
        index => {
            let (zero, first, last, ln, lz, threshold) = SYSTEMS[index];
            Staquia::create(zero, first, last, ln, lz, threshold).expect("valid system")
        }
    }
}

/// The position of a string, also when it reached the threshold (it is still valid).
fn parse(system: &Staquia, string: &str) -> Position {
    match system.forge(string) {
        Ok(position) | Err(PositionError::ThresholdReached { position, .. }) => position,
        Err(error) => panic!("the fixture position {string:?} is not valid: {error}"),
    }
}

/// Encodes a result as `generate.ts` does.
fn encode(result: Result<Position, PositionError>) -> String {
    match result {
        Ok(position) => position.to_string(),
        Err(PositionError::ThresholdReached { position, .. }) => format!("!threshold:{position}"),
        Err(PositionError::InvalidCharacter { index, .. }) => format!("!invalid:{index}"),
        Err(PositionError::SystemMismatch { .. }) => "!mismatch".to_owned(),
        Err(PositionError::CollisionRisk { position, random }) => {
            format!("!collision:{position}:{random}")
        }
        Err(error) if error.is_overflow() => "!overflow".to_owned(),
        Err(error) => panic!("unexpected error {error}"),
    }
}

/// Fails with the first differences found.
fn report(failures: &[String], total: usize) {
    assert!(
        failures.is_empty(),
        "{} of {total} operations differ from JavaScript:\n{}",
        failures.len(),
        failures
            .iter()
            .take(15)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

struct Task {
    id: u32,
    position: String,
}

impl Task {
    fn new(id: u32, position: &str) -> Self {
        Self {
            id,
            position: position.to_owned(),
        }
    }
}

impl Item for Task {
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

/// The JavaScript `LexicalErrorType` of an error.
fn kind(error: &LexicalError<u32>) -> &'static str {
    match error {
        LexicalError::Position(_)
        | LexicalError::InvalidPosition { .. }
        | LexicalError::MissingNeighbors(_) => "position",
        LexicalError::NotFound(_) => "not-found",
        LexicalError::NotAdjacent { .. } | LexicalError::SelfNeighbor(_) => "not-adjacent",
        LexicalError::DuplicateId(_) => "duplicate-id",
        LexicalError::NotOrdered { .. } => "not-ordered",
        // Rust only (`use_system`), never returned by the recorded operations
        LexicalError::NotEmpty => "not-empty",
    }
}

fn affected<'a>(items: impl IntoIterator<Item = &'a staquia::LexicalItem<Task>>) -> String {
    let mut ids: Vec<u32> = items.into_iter().map(|item| item.value().id).collect();
    ids.sort_unstable();
    format!(
        "ok:{}",
        ids.iter().map(u32::to_string).collect::<Vec<_>>().join(",")
    )
}

fn state(list: &LexicalList<Task>) -> String {
    list.iter()
        .map(|item| {
            // The value always holds the same position as the item
            assert_eq!(item.value().position, item.position().to_string());
            format!("{}={}", item.value().id, item.position())
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn rows(arguments: &str) -> Vec<Task> {
    if arguments.is_empty() {
        return Vec::new();
    }
    arguments
        .split(',')
        .map(|row| {
            let (id, position) = row.split_once('=').expect("id=position");
            Task::new(id.parse().expect("id"), position)
        })
        .collect()
}

fn id(text: &str) -> Option<u32> {
    (!text.is_empty()).then(|| text.parse().expect("id"))
}

/// The noisy systems of `generate.ts` by name.
fn noisy(name: &str, noise: &str) -> Staquia {
    let noise = match noise {
        "low" => Noise::Low,
        "high" => Noise::High,
        other => panic!("unknown noise {other}"),
    };
    let base = match name {
        "alphabet" => Options::alphabet(),
        "default" => Options::default(),
        "ascii" => Options::ascii(),
        "base36" => Options::base36(),
        "tiny" => Options {
            zero: '!',
            first: 'a',
            last: 'z',
            characters: None,
            ln: 2,
            lz: 4,
            threshold: 0.0,
            ..Options::default()
        },
        other => panic!("unknown system {other}"),
    };
    Staquia::create_with_options(Options { noise, ..base }).expect("valid system")
}
