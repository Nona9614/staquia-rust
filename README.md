<img src="https://nona9614.github.io/staquia/brand/staquia.svg" alt="" width="72" align="right" />

# staquia

[![crates.io](https://img.shields.io/crates/v/staquia.svg)](https://crates.io/crates/staquia)
[![CI](https://github.com/Nona9614/staquia-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/Nona9614/staquia-rust/actions/workflows/ci.yml)
[![docs.rs](https://img.shields.io/docsrs/staquia)](https://docs.rs/staquia)
[![MSRV](https://img.shields.io/badge/rustc-1.85+-blue.svg)](#install)
[![license](https://img.shields.io/crates/l/staquia.svg)](#license)

Short lexicographic positions for ordered lists: moving an item writes one row.

- Zero dependencies, no `unsafe`, nothing panics.
- Positions are `Copy` values that never allocate.
- The same positions in all seven languages, checked with more than 50,000 recorded operations.

Staquia is a configurable, zero dependency, lexicographic **position** algorithm. It solves the reinsertion and sorting problem of long lists: every item stores a short string position, and sorting those strings gives the order of the list.

When an item is moved, only **its own** position changes, the surrounding items never need to be updated. This makes it ideal for lists and tables stored in a database, where reordering one row should mean writing one row.

To have a full detailed explanation you can go to the [documentation site](https://nona9614.github.io/staquia/#view=get-started&lang=rust), which opens with every example in Rust.

<!-- stq:begin libraries -->
This crate is the Rust version of Staquia, which exists in seven languages. For the same system and operations all of them create **the same positions**, so a Rust service can read and write the positions stored by a JavaScript app. The tests of the repository replay more than 50,000 operations recorded with the JavaScript library and assert the same strings.

| Language | Package | Latest version |
| -------- | ------- | -------------- |
| JavaScript | [staquia on npm](https://www.npmjs.com/package/staquia) | [![latest JavaScript version](https://img.shields.io/npm/v/staquia?label=npm)](https://www.npmjs.com/package/staquia) |
| Rust (this one) | [staquia on crates.io](https://crates.io/crates/staquia) | [![latest Rust version](https://img.shields.io/crates/v/staquia?label=crates.io)](https://crates.io/crates/staquia) |
| Python | [staquia on PyPI](https://pypi.org/project/staquia/) | [![latest Python version](https://img.shields.io/pypi/v/staquia?label=PyPI)](https://pypi.org/project/staquia/) |
| C# | [Staquia on NuGet](https://www.nuget.org/packages/Staquia) | [![latest C# version](https://img.shields.io/nuget/v/Staquia?label=NuGet)](https://www.nuget.org/packages/Staquia) |
| Java | [io.github.nona9614:staquia on Maven Central](https://central.sonatype.com/artifact/io.github.nona9614/staquia) | [![latest Java version](https://img.shields.io/maven-metadata/v?metadataUrl=https%3A%2F%2Frepo1.maven.org%2Fmaven2%2Fio%2Fgithub%2Fnona9614%2Fstaquia%2Fmaven-metadata.xml&label=Maven%20Central)](https://central.sonatype.com/artifact/io.github.nona9614/staquia) |
| Swift | [staquia-swift (Swift Package Manager)](https://github.com/Nona9614/staquia-swift) | [![latest Swift version](https://img.shields.io/github/v/tag/Nona9614/staquia-swift?sort=semver&label=tag)](https://github.com/Nona9614/staquia-swift) |
| Go | [github.com/Nona9614/staquia-go](https://pkg.go.dev/github.com/Nona9614/staquia-go) | [![latest Go version](https://img.shields.io/github/v/tag/Nona9614/staquia-go?sort=semver&label=tag)](https://pkg.go.dev/github.com/Nona9614/staquia-go) |
<!-- stq:end libraries -->

- [Install](#install)
- [Quick start](#quick-start)
- [How positions work](#how-positions-work)
- [Creating a system](#creating-a-system) (and [presets](#presets))
- [Positions](#positions)
- [Errors](#errors)
- [Lexical list](#lexical-list)
- [Storing positions in a database](#storing-positions-in-a-database)
- [Differences with JavaScript](#differences-with-javascript)
- [Running the tests](#running-the-tests)
- [License](#license)

## Install

```bash
cargo add staquia
```

The crate has no dependencies and no `unsafe` code, and needs Rust 1.85 or later (the first version with the 2024 edition). The API documentation is on [docs.rs](https://docs.rs/staquia), and the guides (how positions work, using them in a database, error handling) are on the [documentation site](https://nona9614.github.io/staquia/#view=get-started&lang=rust), with Rust examples.

## Quick start

```rust
use staquia::{Item, LexicalList, Position, Staquia};

struct Task {
    id: u32,
    title: &'static str,
    position: String,
}

impl Item for Task {
    type Id = u32;
    fn id(&self) -> &u32 { &self.id }
    fn position(&self) -> &str { &self.position }
    fn set_position(&mut self, position: &Position) { self.position = position.to_string(); }
}

fn main() -> Result<(), staquia::Error<u32>> {
    let system = Staquia::alphabet();
    let mut list = LexicalList::new(system);

    // Every new position ends with one random digit (the low noise of the presets)
    list.push(Task { id: 1, title: "Write", position: String::new() })?; // "mmmmm" and a random digit
    list.push(Task { id: 2, title: "Review", position: String::new() })?; // "mmmmn" and a random digit
    list.push(Task { id: 3, title: "Publish", position: String::new() })?; // "mmmmo" and a random digit

    // Moves "Publish" between "Write" and "Review": only its position changes
    let moved = list.move_to(&3, Some(&1), Some(&2))?.value();
    println!("{} is the only row to save", moved.title);

    // The list in order: Write, Publish, Review
    for item in list.iter() {
        println!("{} {}", item.value().position, item.value().title);
    }
    Ok(())
}
```

It prints `Publish is the only row to save`, then the three rows in their new order, the moved one with a position between the other two.

More in the `examples/` folder: `cargo run --example basic` and `cargo run --example list`.

## How positions work

A system has a zero character and a range of characters from `first` to `last`: they are the digits of a number system of base `(last - first) + 2`. A position is a number written with those digits, split in two sections:

- `N`, of a fixed length `ln`: stacking an item before or after the list adds or subtracts `1` here, so positions never get longer.
- `Z`, of up to `lz` digits: moving an item between two adjacent positions takes the middle value here, one digit longer.

Positions compare exactly as their strings, so a database sorts them with a plain `ORDER BY position`. Moving items again and again into the same gap makes positions grow: the system warns at the **threshold** length and fails at the **overflow** length, and the list can then be repaired around that item (`repair`, only the positions near it spaced again) or rebalanced (every position spaced again).

## Creating a system

```rust
use staquia::{Options, Staquia};

// The alphabet: "!" is 0, "a" is 1 and "z" is 26, a base 27 system
let alphabet = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;

// The default system, the same one as `Staquia.default()` in JavaScript:
// "!", from "°" (U+00B0) to "ұ" (U+04B1), base 1027, ln = 5, lz = 20, threshold 0.15, low noise
let system = Staquia::default();

// Only some options changed
let longer = Staquia::create_with_options(Options { ln: 6, ..Options::default() })?;
# Ok::<(), staquia::Error>(())
```

`create` validates the configuration (cheap checks) and returns a `CreateError` when:

- the characters are not `zero < first <= last`,
- a character is above `U+FFFF`, or the range includes the surrogates (`U+D800` to `U+DFFF`), so Rust, JavaScript, UTF-8 and UTF-16 compare them in the same order,
- `ln` or `lz` is `0`, or `ln + lz` is above `MAX_LENGTH` (32),
- the threshold factor is not from `0` to `1`.

`create_with_options` also returns `CreateError::Noise` when the noise doesn't leave 2 digits of `lz`. The same rules and messages as the JavaScript and Python libraries.

A `Staquia` is a small `Copy` value. `system.configure(options)` changes one when the program runs (settings read at startup, for example), with the same validation, and keeps it as it was on error.

### Presets

Ready to use systems, no parameters to choose. Change their lengths with the same `Options` constructors:
`Staquia::create_with_options(Options { ln: 6, ..Options::url_safe() })`.

| Preset | Characters | Base | Start | Pick it when |
| --- | --- | --- | --- | --- |
| `Staquia::ascii()` | `!` + printable ASCII from `#` to `~` without `'`, `\` and `` ` `` | 90 | `PPPPP!` | you want plain ASCII: the most compact per byte, nothing to escape in JSON, SQL or logs |
| `Staquia::url_safe()` | `-`, `0`-`9`, `A`-`Z`, `_`, `a`-`z` | 64 | `VVVVV-` | positions go in URLs, file names or HTML ids |
| `Staquia::base36()` | `0`-`9`, `a`-`z` | 36 | `iiiii0` | the column is case insensitive (MySQL's default) or keys must be alphanumeric |
| `Staquia::alphabet()` | `!` + `a`-`z` | 27 | `mmmmm!` | you want to read them in logs and docs (every example here uses it) |
| `Staquia::default()` | `!` + `°` to `ұ` | 1027 | `ʰʰʰʰʰ!` | the shortest in characters (PostgreSQL `varchar(n)` counts characters) |

The characters of `url_safe` are the ones of URL safe base64, but sorted by their code instead of the base64 order: positions are sort keys, not encoded data, so they keep the order a database compares them in.

Any other set of characters works too, not only a range: `Staquia::from_characters(&"...", ln, lz, threshold)` takes the zero followed by every digit, sorted by their code. It is a reference to a static string (written `&"..."`), so positions keep only a pointer to it.

```rust
use staquia::Staquia;

// The digits without the vowels: "0" is the zero, base 22
let system = Staquia::from_characters(&"0bcdfghjklmnpqrstvwxyz", 5, 15, 0.15)?;
assert_eq!(system.start()?.to_string(), "nnnnn0");
# Ok::<(), staquia::Error>(())
```

**Why 32.** The JavaScript library has no fixed limit, but a Rust `Position` keeps its digits in a fixed array (32 digits, plus one so an overflow error can show the position that caused it), so it is a `Copy` value (88 bytes) that never allocates. 32 is more than lists need: the default system uses 25 (`ln = 5`, `lz = 20`), `N` stacks about 5.7 × 10¹⁴ items in each direction, and a longer `Z` only allows more moves into the same gap (176 with 25 digits, 242 with 32) before the list has to be rebalanced, which happens with any limit. Longer positions also cost space in the database and its index (up to 3 bytes per digit in UTF-8).

### In a `const` or a `static`

Meant for apps that keep their system or their list in a `const`, a `static` or a `thread_local!` and fill it in their own startup (after reading their settings or their database), without a `OnceLock` or a `LazyLock`:

- **The presets are `const fn`** with their data written by hand (the tests prove each one equals `create_with_options` with its options): `Staquia::default()`, `alphabet()`, `ascii()`, `url_safe()` and `base36()` never fail and need no `Result`. The `Default` trait still works and gives the same system.
- **`staquia!` creates any other system while compiling**: `staquia!()` (the default), `staquia!(options)` or `staquia!(zero, first, last, ln, lz, threshold)`. The compiler validates it, so a broken rule is a compile error, not a `Result`. Its arguments must be known at compile time; options read when the program runs still go through `create`.
- **`LexicalList::new` is `const fn`**, and `use_system(system)` gives an empty list another system later (`LexicalError::NotEmpty` once it has values, as its positions belong to its system).

```rust
use staquia::{Item, LexicalList, Options, Position, Staquia, staquia};
use std::cell::RefCell;
# #[derive(Debug)]
# struct Task { id: u32, position: String }
# impl Item for Task {
#     type Id = u32;
#     fn id(&self) -> &u32 { &self.id }
#     fn position(&self) -> &str { &self.position }
#     fn set_position(&mut self, position: &Position) { self.position = position.to_string(); }
# }

static WIDE: Staquia = staquia!(Options { ln: 8, ..Options::ascii() });

thread_local! {
    static TASKS: RefCell<LexicalList<Task>> = const { RefCell::new(LexicalList::new(Staquia::default())) };
}

// The startup of the app: the system of the stored positions, then the stored rows
let rows = vec![Task { id: 1, position: "mmmmm!".into() }];
TASKS.with(|tasks| -> Result<(), staquia::Error<u32>> {
    let mut tasks = tasks.borrow_mut();
    tasks.use_system(staquia!('!', 'a', 'z', 5, 15, 0.15))?;
    tasks.set(rows)?;
    Ok(())
})?;
# Ok::<(), staquia::Error<u32>>(())
```

A list's `HashMap` starts with fixed hash keys (the random ones of `HashMap::new()` can't be created in a `const`) and gets random keys the first time a value is added, before any id is stored.

## Positions

```rust
use staquia::Staquia;

let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;

let start = system.start()?; // "mmmmm!": the middle digit, as much room before as after
let next = system.next(&start)?; // "mmmmn!"
let previous = system.previous(&start)?; // "mmmml!"
let core = system.core(&start, &next)?; // "mmmmmn": between both, the order of the arguments doesn't matter

// From a stored string; shorter strings are completed with zeroes to the right
let stored = system.forge("xy")?; // "xy!!!!"

// Positions implement Ord, Eq and Hash with the same order as their strings
assert!(previous < start && start < core && core < next);
assert_eq!(core.to_string(), "mmmmmn");
# Ok::<(), staquia::Error>(())
```

A `Position` is a `Copy` value that lives on the stack: its digits in a fixed array (`MAX_LENGTH` plus one, for the position of an overflow error) and the signature of the system that created it (its characters and `ln`), with no reference to the system. `Display` writes its string, the value to store. `n()`, `z()` and `digits()` give its digits, and `Staquia::from_digits` creates a position back from them.

## Errors

Nothing panics: every operation that can fail returns a `Result` with an error enum.

| Error | When |
| --- | --- |
| `PositionError::InvalidCharacter` | `forge` found a character that is not a digit of the system |
| `PositionError::Overflow` | the position would be longer than `ln + lz`: the error has that position, to log it |
| `PositionError::EdgeReached` | `next` of the last value of `N`, or `previous` of the first one |
| `PositionError::ThresholdReached` | the position reached the threshold: it is still valid (the error has it) but the list should be rebalanced |
| `PositionError::SystemMismatch` | the position was created by a system with another configuration |
| `PositionError::CollisionRisk` | the random digits of the noise didn't fit whole: the position is valid (the error has it) but more likely to collide |
| `CreateError` | `create` received an invalid configuration |
| `LexicalError<K>` | an operation of a list failed, see below |

`staquia::Error<K>` combines all of them with `From` implementations, so `?` works with every operation in the same function without boxing the errors. The helpers `is_overflow()`, `is_dangerous()`, `is_collision_risk()`, `is_mismatch()` and `is_invalid()` mirror the JavaScript error classes.

## Lexical list

`LexicalList` keeps the order of your values and their positions in sync, as a doubly linked list of ids in a `HashMap` (no pointers, no `Rc`). Implement `Item` for your type: an id, the stored position string, and `set_position`, which receives every new position.

| Method | |
| --- | --- |
| `push(value)` / `unshift(value)` | adds at the end / start |
| `move_to(&id, previous, next)` | moves between two neighbors (`None` for an end), only the moved item changes |
| `delete(&id)` | removes the item and gives its value back |
| `set(values)` | loads rows already sorted by position, verified and not changed |
| `use_system(system)` | gives an empty list another system, before `set` (`NotEmpty` once it has values) |
| `set_untrusted(values)` | loads rows and repairs them: sorted, duplicates and invalid positions given new ones |
| `sort_by(compare)` | sorts and spaces every position again from the start |
| `rebalance()` | spaces every position again keeping the order, to retry after a gap is exhausted |
| `repair(&id)` / `repair_with(&id, reach)` | spaces again only the positions around an item (`DEFAULT_REACH` = 8 items on each side at first), to retry after its gap is exhausted |
| `head()` / `tail()` | the position a new item would get at the start / end |
| `first()`, `last()`, `find(&id)`, `find_mut(&id)`, `at(index)`, `iter()`, `len()` | reading |
| `select(&id)`, `selected()`, `deselect()` | the selected item, cleared when it is deleted |

When an operation fails, neither the list nor your values are changed. `push`, `unshift`, `set` and `set_untrusted` take ownership of the values, so on failure they return a `Rejected` with the error and the values given back (`rejected.into_value()`), for example to retry after `rebalance()`:

```rust
# use staquia::{Item, LexicalList, Position, Staquia};
# struct Task { id: u32, position: String }
# impl Item for Task {
#     type Id = u32;
#     fn id(&self) -> &u32 { &self.id }
#     fn position(&self) -> &str { &self.position }
#     fn set_position(&mut self, position: &Position) { self.position = position.to_string(); }
# }
# let mut list = LexicalList::new(Staquia::default());
# list.push(Task { id: 1, position: String::new() })?;
let task = Task { id: 2, position: String::new() };
match list.push(task) {
    Ok(item) => println!("save {}", item.value().position),
    Err(rejected) => {
        let task = rejected.into_value();
        for item in list.rebalance()? {
            println!("save {}", item.value().position);
        }
        list.push(task)?;
    }
}
# Ok::<(), staquia::Error<u32>>(())
```

The operations that change many positions (`set_untrusted`, `sort_by`, `rebalance`, `repair`) return the affected items, the only rows to save.

`rebalance` changes almost every position of the list. When a `move_to` fails because its gap is exhausted, `repair` is enough: the item and `reach` items on each side of it get new positions spread evenly between the two items around them, which don't change.

```rust
# use staquia::{Item, LexicalError, LexicalList, Position, Staquia};
# #[derive(Clone)]
# struct Task { id: u32, position: String }
# impl Item for Task {
#     type Id = u32;
#     fn id(&self) -> &u32 { &self.id }
#     fn position(&self) -> &str { &self.position }
#     fn set_position(&mut self, position: &Position) { self.position = position.to_string(); }
# }
# let mut list = LexicalList::new(Staquia::create('!', 'a', 'z', 5, 15, 0.15)?);
# for id in 1..=40 {
#     list.push(Task { id, position: String::new() })?;
# }
# let (mut previous, next) = (10, 11);
# let id = loop {
#     let id = list.len() as u32 + 1;
#     list.push(Task { id, position: String::new() })?;
#     if list.move_to(&id, Some(&previous), Some(&next)).is_err() {
#         break id;
#     }
#     previous = id;
# };
match list.move_to(&id, Some(&previous), Some(&next)) {
    Ok(item) => println!("save {}", item.value().position),
    Err(LexicalError::Position(_)) => {
        // The items borrow the list: copy the rows out before the next change
        let mut rows: Vec<Task> = list.repair(&previous)?.iter().map(|item| item.value().clone()).collect();
        rows.push(list.move_to(&id, Some(&previous), Some(&next))?.value().clone());
        println!("save {} rows", rows.len()); // usually 18 or fewer, in one transaction
    }
    Err(error) => return Err(error.into()),
}
# Ok::<(), staquia::Error<u32>>(())
```

`repair` takes any item next to the full gap: the item before it, or the one after it when the move goes to the top and there is no item before it (`list.repair(previous.or(next))`, both `Option`s).

The new positions are as short as possible, at most two digits longer than `N`. When the items don't fit in that length the reach is doubled and it tries again; a window that reaches an end of the list stacks its positions from the other side, and one that covers the whole list is a `rebalance`. `repair_with(&id, 32)` starts with another reach.

## Storing positions in a database

<!-- stq:begin database -->
Store the position in a text column and always read the rows `ORDER BY position`. The database **must compare the positions byte by byte** (a binary collation), otherwise its order won't match the library order: many collations ignore symbols like the `!` zero, or the letter case.

| Database   | Binary collation                                            |
| ---------- | ----------------------------------------------------------- |
| PostgreSQL | `COLLATE "C"` or `COLLATE "POSIX"`                          |
| MySQL      | `utf8mb4_bin`                                               |
| SQL Server | `Latin1_General_100_BIN2_UTF8` (or any `_BIN2` collation)   |
| SQLite     | `BINARY` (the default)                                      |
| MongoDB    | The default string comparison, without a `collation` option |

```sql
-- PostgreSQL
CREATE TABLE tasks (
  id       serial PRIMARY KEY,
  list_id  integer NOT NULL,
  title    text NOT NULL,
  position varchar(25) COLLATE "C" NOT NULL,
  -- One position per list, checked at the end of the transaction
  CONSTRAINT tasks_position UNIQUE (list_id, position) DEFERRABLE INITIALLY DEFERRED
);
```

`varchar(25)` holds every position of the presets. Check the collation once when you create the table: `SELECT collation_name FROM information_schema.columns WHERE table_name = 'tasks' AND column_name = 'position'` must name a binary collation (empty means the database default, which is rarely binary). A wrong collation fails late, at the first position with a `!`: loading the rows returns a `LexicalError::NotOrdered` error that shows both positions. `set_untrusted` would hide it and rewrite positions on every load, so fix the collation instead.

Only PostgreSQL can defer the unique check to the end of the transaction. SQLite (drop `COLLATE` and `DEFERRABLE`, keep a plain `UNIQUE (list_id, position)`), MySQL and SQL Server check it row by row or statement by statement, so a `repair` or `rebalance` saved row by row can fail: a new position may still belong to a row saved a moment later. Save those rows in two steps in the same transaction: first `UPDATE tasks SET position = CONCAT(' ', id) WHERE id IN (...)` (on SQLite write `' ' || id`: `CONCAT` only exists since SQLite 3.44), then the new positions.

Two users who move items into the same gap at the same time can get the same position (noise makes it rare). The unique constraint rejects the second write: roll back, read the rows again and repeat the move with the new neighbors.

Read the rows `ORDER BY position` into a list with `set(rows)`, and save only the rows each operation returns. A new row has no id until the `INSERT`, so take its position first, `list.tail()` for the end or `list.head()` for the top, and let the database give the id: `INSERT INTO tasks (list_id, title, position) VALUES (...) RETURNING id`. The [Database chapter](https://nona9614.github.io/staquia/#view=database&lang=rust) has the tables for SQLite, MySQL and SQL Server, the ORM recipes and how to migrate an integer order column.
<!-- stq:end database -->

## Concurrent edits (noise)

When two clients move an item into the same gap at the same time, both get the **same** position and the unique constraint of the database rejects one of the writes. With `noise` every new position ends with random digits, so both writes succeed. The default system and the presets have **low** noise; `Staquia::create` and `Staquia::from_characters` have none unless you pass it:

```rust
use staquia::{Noise, Options, Staquia};

let system = Staquia::create_with_options(Options { noise: Noise::High, ..Options::default() })?;
assert_eq!(system.start()?.len(), 7); // `N` and two random digits
# Ok::<(), staquia::Error>(())
```

| Noise | Random digits | Collision odds of two clients (default system) | Moves into one gap (default system) |
| --- | --- | --- | --- |
| `Noise::Off` (`create`) | 0 | always the same position | 160 to 176 |
| `Noise::Low` (presets) | 1 | 1 in 1,026 | about 100 to 158 |
| `Noise::High` | 2 | 1 in about a million | about 98 to 150 |

- The two items keep an arbitrary but **stable** order: the strings never change, so every client and every `ORDER BY` sees the same one.
- Positions still sort as **plain strings** (`COLLATE "C"`): the random digits never make a position pass its neighbor, and a position never ends with the zero.
- A collision needs the same gap, the same moment (before the clients see each other's writes) and the same random digits: with `k` clients about `k(k-1)/2 / (base^(r-1) * (base-1))`. Systems with a small base have higher odds (`alphabet` with `High`: 1 in 702), and the unique constraint catches the rest: that client retries.
- The digits are taken from `lz` (so fewer moves fit into the same gap, measured above), which must leave 2 for the order (`lz >= digits + 2`, otherwise `CreateError::Noise`). When they don't fit whole a `PositionError::CollisionRisk` is returned with the valid position (after the threshold, before the overflow): `repair` the list.
- Only `start`, `next`, `previous` and `core` (and so `push`, `unshift` and `move_to`) are noisy. `rebalance`, `sort_by`, `set`, `set_untrusted` and `repair` stay deterministic.
- `system.deterministic()` turns the noise off until `system.noisy()`, and `system.is_collision_risk(&position)` tells whether the random digits no longer fit whole after a position.
- The random digits come from the built-in randomizer, see below.

### The randomizer

The random digits come from **SplitMix64**, built into the crate (no trait, generic or option to replace it, no dependency), the same generator as the JavaScript library:

- **Enough for the noise, not for secrets.** It is not a cryptographic generator and doesn't need to be: positions are not secrets, the noise only has to make two clients draw different digits. SplitMix64 has 64 bits of state, passes the BigCrush statistical tests and needs a few integer operations per digit.
- **One state per thread**, seeded once from the operating system (the keys of the standard library's `RandomState`), so you never need to seed it, and `Staquia` stays a `Copy` value whose methods take `&self`.
- **The same in both languages:** `staquia::noise_seed(42)` seeds the current thread, and gives the same digits on every run and the same positions as JavaScript's `noiseSeed(42)`, for tests. On WebAssembly in a browser, call it once with a seed from `crypto.getRandomValues`.
- Never give every client the same seed (a constant or the clock), or they all draw the same digits and collide again.

## Traits

Like the JavaScript and C# libraries, a system implements traits, so your code can depend on what it uses and swap the system (a fake or a wrapper in your tests): `Forger` (`start`, `next`, `previous`, `core`, `forge`, `from_digits`), `Spacer` (`spread`, `stack_room`), `OverflowVerifier` (`has_overflow`, `is_threshold_reached`) and `ConfigurableNoise` (`noisy`, `deterministic`). The methods of `Staquia` work without importing them.

```rust
use staquia::{Forger, Position, PositionError, Staquia};

// Depends on the trait only: the system in production, anything that implements it in a test
fn between(forger: &impl Forger, before: &Position, after: &Position) -> Result<String, PositionError> {
    Ok(forger.core(before, after)?.to_string())
}

let mut system = Staquia::alphabet();
system.deterministic();
let start = system.start()?;
println!("{}", between(&system, &start, &system.next(&start)?)?); // "mmmmmn"
# Ok::<(), staquia::Error>(())
```

The list has no traits: it is one concrete collection, like `Vec`, and your values already plug into it through `Item`.

## Differences with JavaScript

The logic and the positions are the same; the API follows Rust conventions:

- `Result<T, E>` with error enums instead of the `Ok`/`Err` classes (whose `expect` and `unwrap` work like Rust's), and `?` instead of chaining results into `next`/`core`.
- `Staquia::create_with_options(Options)` and `Staquia::default()`. The JavaScript option to replace the position and number classes has no equivalent: add methods to `Position` with a trait of your own.
- `Staquia::from_digits(&[u16])` instead of `from(IDigits)`, the digits most significant first.
- `move_to` instead of `move` (a keyword), `sort_by` with a comparison of your values, `iter()` instead of `toArray()`, `at(usize)`.
- `repair(&id)` and `repair_with(&id, reach)` instead of the optional `reach` of `repair(id, reach?)`, and `staquia::DEFAULT_REACH` instead of `LexicalList.DEFAULT_REACH`. `repair` returns the affected items only, like JavaScript's.
- `Options { noise: Noise::High, .. }` instead of `{ noise: "high" }`, and `staquia::noise_seed(u64)` instead of `noiseSeed(seed?)` (no argument in JavaScript takes a new seed from the platform). `create_with_options` rejects a noise that doesn't leave 2 digits of `lz` (`CreateError::Noise`), like JavaScript.
- The presets, `create`, `create_with_options`, `from_characters` and `LexicalList::new` are `const fn`, and `staquia!` creates a system while compiling: JavaScript has no `const` objects, so there a module creates them when it loads.
- `delete` gives the value back. `set` and `set_untrusted` are two methods instead of the `untrusted` option.
- `sort_by` and `rebalance` work like JavaScript's `sort` and `rebalance` (0.5.1 and later): all or nothing, the room for every position is verified first, so a failure leaves the list unchanged.
- Ids can't be `null`, so there is no invalid id error, and the list can't contain a cycle, so there is no map overflow error.
- `InvalidCharacter.index` counts characters; JavaScript counts UTF-16 units. They are the same for every valid string, as systems only use characters up to `U+FFFF`.
- `Position::len()` is the length of the stored string (`"mmmmm!"` is 6); JavaScript's `position.length` is the length measured when the position was created, which doesn't count the zeroes that complete it (5). The checks (`has_overflow`, `is_threshold_reached` and the errors) use that measured length in both libraries.
- An `Overflow` keeps the position that caused it, like JavaScript. When a string or digits given to `forge` or `from_digits` are longer than one digit past the limit, the position is cut there and the error's `length` has the full length.

## Running the tests

```bash
cargo test
```

The 219 tests of the JavaScript library are ported with the same names: the ones of the internal numbers and
algorithms (`number/`, `algorithms/`, `composer.test.ts`, `forger/`) are unit tests inside `src/`, the `staquia/` specs
are `tests/staquia/` (its presets are `tests/rust_presets.rs`) and the `lexical-list/` specs are `tests/list/`, one file per group of tests. The tests of the
Rust-only API are in `tests/rust_*`.

`tests/cross_language/` replays the operations recorded in `tests/fixtures/*.tsv` with the JavaScript library. These fixtures (1.5 MB) are only in the repository, not in the published crate, whose other tests still run with `cargo test`. To record them again, from the `javascript/` folder of the staquia repository:

```bash
node_modules/.bin/tsx ../rust/tests/fixtures/generate.ts
```

## License

MIT (see `LICENCE`), the same as the JavaScript library.
