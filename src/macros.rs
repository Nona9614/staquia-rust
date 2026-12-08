//! `staquia!`: a system validated while compiling.

/// Creates a system **while compiling**, for a `const`, a `static` or any value known at compile time: the
/// options are validated by the compiler, so it needs no [`Result`] and an invalid system is a compile error,
/// never a runtime one.
///
/// - `staquia!()`: the default system, like [`Staquia::default`](crate::Staquia::default).
/// - `staquia!(options)`: like [`Staquia::create_with_options`](crate::Staquia::create_with_options).
/// - `staquia!(zero, first, last, ln, lz, threshold)`: like [`Staquia::create`](crate::Staquia::create).
///
/// The arguments must be known at compile time. For options read when the program runs (settings, a
/// database) use `create` or `create_with_options`, which return a `Result`. The presets
/// ([`Staquia::ascii`](crate::Staquia::ascii)…) are `const fn` too and need no macro.
///
/// ```
/// use staquia::{Item, LexicalList, Options, Position, Staquia, staquia};
/// use std::sync::Mutex;
/// # #[derive(Debug)]
/// # struct Task { id: u32, position: String }
/// # impl Item for Task {
/// #     type Id = u32;
/// #     fn id(&self) -> &u32 { &self.id }
/// #     fn position(&self) -> &str { &self.position }
/// #     fn set_position(&mut self, position: &Position) { self.position = position.to_string(); }
/// # }
///
/// static ALPHABET: Staquia = staquia!('!', 'a', 'z', 5, 15, 0.15);
/// static WIDE_ASCII: Staquia = staquia!(Options { ln: 8, ..Options::ascii() });
/// static TASKS: Mutex<LexicalList<Task>> = Mutex::new(LexicalList::new(staquia!('!', 'a', 'z', 5, 15, 0.15)));
///
/// assert_eq!(ALPHABET.start()?.to_string(), "mmmmm!");
/// assert_eq!(WIDE_ASCII.ln(), 8);
/// # Ok::<(), staquia::Error>(())
/// ```
///
/// A broken rule doesn't compile (here `zero` must be before `first`):
///
/// ```compile_fail
/// use staquia::{Staquia, staquia};
///
/// static BROKEN: Staquia = staquia!('z', 'a', 'y', 5, 15, 0.15);
/// ```
#[macro_export]
macro_rules! staquia {
    () => {
        $crate::Staquia::default()
    };
    ($options:expr $(,)?) => {
        const { $crate::__private::expect_valid($crate::Staquia::create_with_options($options)) }
    };
    ($zero:expr, $first:expr, $last:expr, $ln:expr, $lz:expr, $threshold:expr $(,)?) => {
        const {
            $crate::__private::expect_valid($crate::Staquia::create(
                $zero, $first, $last, $ln, $lz, $threshold,
            ))
        }
    };
}

/// Used by `staquia!`, not part of the API.
#[doc(hidden)]
pub mod __private {
    use crate::{CreateError, Staquia};

    /// The system, or a compile error that names the broken rule (a `panic!` in a `const` stops the build).
    pub const fn expect_valid(system: Result<Staquia, CreateError>) -> Staquia {
        match system {
            Ok(system) => system,
            Err(CreateError::Order { .. }) => {
                panic!("staquia!: the characters must be zero < first <= last")
            }
            Err(CreateError::Character(_)) => panic!(
                "staquia!: the characters must be up to U+FFFF, and first..=last can't include the surrogates"
            ),
            Err(CreateError::Length { .. }) => {
                panic!(
                    "staquia!: ln and lz must be at least 1, and ln + lz at most staquia::MAX_LENGTH"
                )
            }
            Err(CreateError::Threshold(_)) => {
                panic!("staquia!: the threshold must be a number from 0 to 1")
            }
            Err(CreateError::FewCharacters(_)) => {
                panic!("staquia!: a character set needs the zero and at least one digit")
            }
            Err(CreateError::Unsorted(_)) => panic!(
                "staquia!: the characters of a set must be sorted by their code, without repeating any"
            ),
            Err(CreateError::Noise { .. }) => {
                panic!("staquia!: with noise, lz must be at least noise.digits() + 2")
            }
        }
    }
}
