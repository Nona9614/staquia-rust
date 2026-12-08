# Staquia (Rust) Changelog

Select a version below to view the changelog history:

- [Staquia 0.6.0](#V0.6.0) **Current**
- [Staquia 0.5.0](#V0.5.0)
- [Staquia 0.4.0](#V0.4.0)
- [Staquia 0.3.1](#V0.3.1)
- [Staquia 0.3.0](#V0.3.0)
- [Staquia 0.2.0](#V0.2.0)
- [Staquia 0.1.0](#V0.1.0)

## V0.6.0

The same positions as 0.5.0. Rust only: the other libraries have no `const`.

- **Systems and lists in a `const` or a `static`**, for apps that fill them in their own startup without a `OnceLock` or a `LazyLock`:
  - The presets `Staquia::default()`, `alphabet()`, `ascii()`, `url_safe()` and `base36()` are `const fn` with their data written by hand (a test proves each equals `create_with_options` with its options). `Staquia::default()` and `Options::default()` are `const fn` too; the `Default` trait gives the same values.
  - `create`, `create_with_options`, `from_characters` and `options` are `const fn`.
  - `staquia!` creates a system while compiling: `staquia!()`, `staquia!(options)` or `staquia!(zero, first, last, ln, lz, threshold)`. The compiler validates it, so a broken rule is a compile error.
  - `LexicalList::new` is `const fn`. Its items start with fixed hash keys and get random ones, like `HashMap::new()`, the first time a value is added.
- `LexicalList::use_system(system)` gives an empty list another system; `Staquia::configure(options)` changes a system when the program runs, validated, and keeps it on error.
- **Breaking:** `LexicalError` has a new variant, `NotEmpty` (returned by `use_system` on a list with values): a `match` that lists every variant needs a new arm or a `_`.

## V0.5.0

The same positions as 0.4.0, the JavaScript library 0.8.0 and the Go module 0.1.0.

- README: the retry when two users move into the same gap (roll back, read again, move again); the repair example copies the rows out of the list before the retried move, and the `repair` docs say why (the items borrow the list).
- README: the quick start prints its result and has no warnings; a "Storing positions in a database" section; the seven packages and versions; which id `repair` takes when the move goes to the top.
- **Breaking:** `LexicalError::NotOrdered` has two new fields, `previous_position` and `position`: patterns that list every field need `..` or the new names. The not-ordered error of `set` names the two positions as they were received, and tells first to check that the database compares positions byte by byte (Postgres: `COLLATE "C"`): rows read with `ORDER BY position` come out of order with a wrong collation, and `set_untrusted` would hide that.

## V0.4.0

The same positions as 0.3.1, the JavaScript library 0.8.0, the Python package 0.1.1 and the C# package 0.2.0.

- **Traits, like the JavaScript and C# interfaces:** `Staquia` implements `Forger` (`start`, `next`, `previous`, `core`, `forge`, `from_digits`), `Spacer` (`spread`, `stack_room`), `OverflowVerifier` (`has_overflow`, `is_threshold_reached`) and `ConfigurableNoise` (`noisy`, `deterministic`), so code can be generic over them and swap the system. The methods still work without importing the traits.
- `Staquia::spread` and `Staquia::stack_room` are public, like in JavaScript and C#.
- The README and the crate documentation (docs.rs) show the Staquia icon, as its logo and favicon.

## V0.3.1

Documentation only, the same code and positions as 0.3.0 (and the JavaScript library 0.8.0).

- The documentation site moved to its own address: [nona9614.github.io/staquia](https://nona9614.github.io/staquia/). The README, the crate homepage and the crate documentation link it; the old `staquia-js` address redirects there.
- The README links the new Python package (`pip install staquia`), which creates the same positions.
- The documentation examples handle every result (`?`, `if let` or `match`) instead of unwrapping it, and the README says that the JavaScript and Python libraries check the configuration with the same rules and messages.

## V0.3.0

The same positions as the JavaScript library 0.7.0.

- Internal: the `Staquia` methods and the list accessors are split by concern into `structs/staquia/{create,noise,properties,forge,verify}.rs` and `lists/{access,selection,ends}.rs`, and the integration tests into folders (`tests/list/`, `tests/staquia/`, `tests/noise/`, `tests/cross_language/`, `tests/rust_list/`), every file under 300 lines. Same API and positions.
- **Breaking: the presets and `Options::default()` have `lz = 20`** (was `15`): positions up to 25 characters, so `varchar(25)` columns. A gap takes 160 to 176 moves instead of 110 to 121 on the default system. `lz` is not part of the signature, so stored positions stay valid.
- **Partial rebalance:** `LexicalList::repair(&id)` and `repair_with(&id, reach)` space again only the positions around an item, keeping the order, to retry after its gap is exhausted. The item and `reach` items on each side of it (`staquia::DEFAULT_REACH`, `8`) get positions spread evenly between the two items around them, at most two digits longer than `N`; when they don't fit the reach is doubled. A window that reaches an end stacks its positions from the other side, one that covers the whole list is a `rebalance()`. All or nothing, and it returns only the affected items. The same positions as JavaScript's `repair`.
- **Noise (concurrent edits):** `Options::noise` (`Noise::Off`, `Low` or `High`: 0, 1 or 2 random digits at the end of `Z` in every new position). Two clients moving an item into the same gap at the same time get different positions (1 in about a million to collide with `High` on the default system), and positions still sort as plain strings: the random digits go after a part that is never the start of the next position, and the last one is never the zero. Only `start`, `next`, `previous` and `core` are noisy; `rebalance`, `sort_by`, `set_untrusted` and `repair` stay deterministic.
- `Staquia::noisy()` and `Staquia::deterministic()` turn the noise on and off without changing the level; `Staquia::is_collision_risk(&position)`.
- **Random digits:** SplitMix64, the same generator as JavaScript, one state per thread seeded from the operating system (`RandomState`, no dependencies). `staquia::noise_seed(u64)` seeds the current thread: the same seed gives the same positions as JavaScript's `noiseSeed`.
- New `PositionError::CollisionRisk { position, random }` (and `is_collision_risk()`): the random digits didn't fit whole, the position is valid but more likely to collide. New `CreateError::Noise` when the noise doesn't leave 2 digits of `lz`.
- **Breaking:** the default system and the presets (`Staquia::default()`, `alphabet()`, `ascii()`, `url_safe()`, `base36()` and their `Options`) have **low noise**: their new positions end with one random digit. `Staquia::create` and `Staquia::from_characters` have none. For the previous positions write `Options { noise: Noise::Off, ..Options::alphabet() }` or call `deterministic()`.
- **Breaking:** `Options` has the new `noise` field (use `..Options::default()` to fill it), and `PositionError` and `CreateError` have new variants.
- Internal: the crate is laid out like the JavaScript library (`aggregates/`, `structs/`, `traits/`, `enums/`), with the number system holding the state and the forgers (`Deterministic`, `Noisy`) swapped through a `Forger` trait without `dyn`.
- `noise.tsv`: Rust replays 7,334 noisy operations recorded with JavaScript (seeded with `noiseSeed`), with the same positions.
- The cross-language fixtures have 3 more scenarios per system that exhaust gaps and repair them: Rust replays 12,712 list operations (771 of them `repair`) and 33,229 position operations recorded with JavaScript.

## V0.2.0

The same positions as the JavaScript library 0.6.0.

- **Presets:** `Staquia::alphabet()` (`!` + `a`-`z`, base 27, readable), `Staquia::ascii()` (printable ASCII without `'`, `\` and `` ` ``, base 90, nothing to escape), `Staquia::url_safe()` (the URL safe base64 characters in code order, base 64) and `Staquia::base36()` (`0`-`9` + `a`-`z`, for case insensitive collations), with `Options::alphabet()`... to change their lengths: `Options { ln: 6, ..Options::url_safe() }`.
- **Character sets:** a system can use any set of characters sorted by their code, not only a range: `Staquia::from_characters(&"0bcd...", ln, lz, threshold)` or `Options::characters`. A set whose digits are consecutive is the same system as that range, and its positions are compatible. New `CreateError::FewCharacters` and `CreateError::Unsorted`.
- The cross-language fixtures cover the presets and a custom set: Rust replays 33,180 position and 5,838 list operations recorded with JavaScript.
- The README and the docs.rs front page link the documentation site in Rust (`#view=get-started&lang=rust`), every example of the site in Rust from the start.
- CI on GitHub Actions: the tests on stable and on Rust 1.85, fmt, clippy and the docs; badge in the README.
- **Breaking:** `Options` has the new `characters` field (use `..Options::default()` to fill it). A `Position` grows from 84 to 88 bytes, still `Copy` and without allocations.

## V0.1.0

The first release: the Rust version of the [staquia](https://nona9614.github.io/staquia-js/) JavaScript library 0.5.1. For the same system and operations both libraries create the same positions, checked with more than 20,000 operations recorded with the JavaScript library.

- `Staquia` creates the positions: `create`, `create_with_options` and `default` (the same default system as JavaScript), `start`, `next`, `previous`, `core`, `forge` and `from_digits`.
- `Position` is a `Copy` value that never allocates. It implements `Ord`, `Eq` and `Hash` with the same order as its string, and `Display` writes the string to store.
- `LexicalList` keeps the order of your values and their positions in sync: `push`, `unshift`, `move_to`, `delete`, `set`, `set_untrusted`, `sort_by` and `rebalance`. When an operation fails, neither the list nor your values are changed.
- Errors are enums with `From` implementations, so `?` works with every operation: `CreateError`, `PositionError`, `LexicalError` and `staquia::Error`, which combines them. Nothing panics.
- Values moved into a list come back on failure in a `Rejected` (`into_value()`), for example to retry after `rebalance()`.
- No dependencies, no `unsafe`, and Rust 1.85 or later (the first version with the 2024 edition).

The differences with the JavaScript API are listed in the README ("Differences with JavaScript").
