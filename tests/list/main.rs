//! The port of the JavaScript `tests/specs/integration-tests/lexical-list/` (108 tests). The tests keep
//! the names of the JavaScript methods.
//!
//! Rust differences: ids can't be `null` or `undefined` (the tests of invalid ids check the closest
//! behavior), `at` takes a `usize`, `sort` is `sort_by` over the values, `destroy` is `clear`, and the list
//! owns the values (the "wrapped object" is `item.value()`).

mod access;
mod add;
mod edge_cases;
mod ends;
mod integrity;
mod move_to;
mod repair;
mod set;
mod sort;

use staquia::{Item, LexicalError, LexicalItem, LexicalList, Position, Staquia};

#[derive(Debug, Clone, PartialEq)]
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

type List = LexicalList<Value>;

fn system() -> Staquia {
    Staquia::create('!', 'a', 'z', 4, 12, 0.15).expect("valid system")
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

fn new() -> List {
    LexicalList::new(system())
}

/// A list with these ids pushed in order (JavaScript `#create`).
fn create(ids: &[u32]) -> List {
    let mut list = new();
    for id in ids {
        list.push(value(*id)).unwrap();
    }
    list
}

/// The position string `offset` places after the start (JavaScript `#position`).
fn position(offset: usize) -> String {
    let system = system();
    let mut position = system.start().unwrap();
    for _ in 0..offset {
        position = system.next(&position).unwrap();
    }
    position.to_string()
}

/// The JavaScript `LexicalErrorType` of an error.
fn kind<K>(error: &LexicalError<K>) -> &'static str {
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

/// The operation failed with an error of this type.
fn assert_lexical_error<T, E: Into<LexicalError<u32>>>(result: Result<T, E>, expected: &str) {
    match result {
        Ok(_) => panic!("A failure of type '{expected}' was expected but the operation succeeded."),
        Err(error) => assert_eq!(kind(&error.into()), expected),
    }
}

fn ids(items: &[&LexicalItem<Value>]) -> Vec<u32> {
    items.iter().map(|item| *item.id()).collect()
}

fn positions(list: &List) -> Vec<String> {
    list.iter()
        .map(|item| item.position().to_string())
        .collect()
}

/// The list has these ids in this order, linked in both directions, with strictly increasing positions
/// written into the values (JavaScript `assert_links`).
fn assert_links(list: &List, expected: &[u32]) {
    assert_eq!(
        list.len(),
        expected.len(),
        "The size of the list does not match."
    );
    if expected.is_empty() {
        assert!(
            list.first().is_none(),
            "An empty list must not have a first item."
        );
        assert!(
            list.last().is_none(),
            "An empty list must not have a last item."
        );
        assert_eq!(list.iter().count(), 0);
        return;
    }
    let (first, last) = (list.first().unwrap(), list.last().unwrap());
    assert_eq!(first.id(), &expected[0], "The first item does not match.");
    assert_eq!(
        last.id(),
        expected.last().unwrap(),
        "The last item does not match."
    );
    assert!(
        first.previous().is_none(),
        "The first item must not have a previous item."
    );
    assert!(
        last.next().is_none(),
        "The last item must not have a next item."
    );
    // Forward traversal
    let mut forward = Vec::new();
    let mut walker = list.first();
    while let Some(item) = walker {
        if forward.len() > expected.len() {
            break;
        }
        forward.push(*item.id());
        walker = item.next().and_then(|id| list.find(id));
    }
    assert_eq!(forward, expected, "Forward traversal does not match.");
    // Backward traversal
    let mut backward = Vec::new();
    let mut walker = list.last();
    while let Some(item) = walker {
        if backward.len() > expected.len() {
            break;
        }
        backward.push(*item.id());
        walker = item.previous().and_then(|id| list.find(id));
    }
    backward.reverse();
    assert_eq!(backward, expected, "Backward traversal does not match.");
    // Iteration and index access
    let items: Vec<&LexicalItem<Value>> = list.iter().collect();
    assert_eq!(ids(&items), expected, "The iteration does not match.");
    for (index, id) in expected.iter().enumerate() {
        assert_eq!(
            list.at(index).map(|item| *item.id()),
            Some(*id),
            "The item at index {index} does not match."
        );
    }
    for item in &items {
        assert_eq!(
            item.value().position,
            item.position().to_string(),
            "The value must hold the position of its item."
        );
    }
    // Positions must be strictly increasing, both as strings (lexical order) and as positions
    for pair in items.windows(2) {
        let (left, right) = (
            pair[0].position().to_string(),
            pair[1].position().to_string(),
        );
        assert!(
            left < right,
            "The position string '{left}' (id: {}) must sort before '{right}' (id: {}).",
            pair[0].id(),
            pair[1].id()
        );
        assert!(
            pair[0].position() < pair[1].position(),
            "The position '{left}' must be less than '{right}'."
        );
    }
}

/// Sorts by the stored position strings, the JavaScript `sort((a, b) => a.position < b.position ? -1 : 1)`.
fn sort_by_position(list: &mut List) {
    list.sort_by(|a, b| a.position.cmp(&b.position)).unwrap();
}

/// `head()` is the position right before the first item (JavaScript `#assert_head`).
fn assert_head(list: &List) {
    let first = *list.first().unwrap().position();
    let head = list.head().unwrap();
    assert_eq!(
        head,
        system().previous(&first).unwrap(),
        "The head must be the previous position of the first item."
    );
    assert!(head < first, "The head must be less than the first item.");
    assert!(
        head.to_string() < first.to_string(),
        "The head string must sort before the first item."
    );
}

/// `tail()` is the position right after the last item (JavaScript `#assert_tail`).
fn assert_tail(list: &List) {
    let last = *list.last().unwrap().position();
    let tail = list.tail().unwrap();
    assert_eq!(
        tail,
        system().next(&last).unwrap(),
        "The tail must be the next position of the last item."
    );
    assert!(last < tail, "The tail must be greater than the last item.");
    assert!(
        last.to_string() < tail.to_string(),
        "The tail string must sort after the last item."
    );
}

/// Pushes new items and moves each one right after the last moved one (starting after `anchor`, before `next`),
/// until that gap is exhausted (JavaScript `#exhaust`). Returns the last moved item and the item that didn't fit.
fn exhaust(list: &mut List, anchor: u32, next: u32) -> (u32, u32) {
    let mut previous = anchor;
    for id in 1000..2000 {
        list.push(value(id)).unwrap();
        if let Err(error) = list.move_to(&id, Some(&previous), Some(&next)) {
            assert_eq!(kind(&error), "position");
            return (previous, id);
        }
        previous = id;
    }
    panic!("The gap was never exhausted.");
}

fn order(list: &List) -> Vec<u32> {
    list.iter().map(|item| item.value().id).collect()
}

/// The seeded random generator of the JavaScript test (mulberry32).
struct Random(i32);

impl Random {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let seed = self.0;
        let mut t = (seed ^ ((seed as u32) >> 15) as i32).wrapping_mul(1 | seed);
        t = t.wrapping_add((t ^ ((t as u32) >> 7) as i32).wrapping_mul(61 | t)) ^ t;
        f64::from((t ^ ((t as u32) >> 14) as i32) as u32) / 4_294_967_296.0
    }

    fn pick(&mut self, values: &[u32]) -> u32 {
        values[(self.next() * values.len() as f64) as usize]
    }
}
