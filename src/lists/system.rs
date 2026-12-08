//! Creating a list and its system.

use std::collections::HashMap;

use super::hasher::ListHasher;
use super::{Item, LexicalList};
use crate::{LexicalError, Staquia};

impl<T: Item> LexicalList<T> {
    /// Creates an empty list that creates the positions with this system.
    ///
    /// Every list needs its own copy of the system (it is a small `Copy` value). Use the same configuration for
    /// every list whose positions are stored together.
    ///
    /// It is a `const fn`: a list can live in a `const`, a `static` or a `thread_local!` with no `OnceLock` or
    /// `LazyLock`, built with a preset ([`Staquia::default`], [`Staquia::ascii`]…) or the
    /// [`staquia!`](crate::staquia!) macro, and filled later by the startup of the app with [`set`](Self::set). Its
    /// items get random hash keys, like a `HashMap::new()`, the first time a value is added.
    ///
    /// ```
    /// # use staquia::{Item, LexicalList, Position, Staquia};
    /// # #[derive(Debug)]
    /// # struct Task { id: u32, done: bool, position: String }
    /// # impl Item for Task {
    /// #     type Id = u32;
    /// #     fn id(&self) -> &u32 { &self.id }
    /// #     fn position(&self) -> &str { &self.position }
    /// #     fn set_position(&mut self, position: &Position) { self.position = position.to_string(); }
    /// # }
    /// # let task = |id| Task { id, done: false, position: String::new() };
    /// # let stored = |id, position: &str| Task { id, done: false, position: position.to_string() };
    /// let mut list = LexicalList::new(Staquia::create('!', 'a', 'z', 5, 15, 0.15)?);
    /// assert!(list.is_empty());
    ///
    /// list.push(task(1))?;
    /// assert_eq!(list.first().map(|item| item.position().to_string()).as_deref(), Some("mmmmm!"));
    /// # Ok::<(), staquia::Error<u32>>(())
    /// ```
    pub const fn new(system: Staquia) -> Self {
        Self {
            system,
            items: HashMap::with_hasher(ListHasher::Fixed),
            first: None,
            last: None,
            selected: None,
        }
    }

    /// The system that creates the positions, for example to [`forge`](Staquia::forge) a stored string before
    /// comparing it with the positions of the list.
    ///
    /// ```
    /// # use staquia::{Item, LexicalList, Position, Staquia};
    /// # #[derive(Debug)]
    /// # struct Task { id: u32, done: bool, position: String }
    /// # impl Item for Task {
    /// #     type Id = u32;
    /// #     fn id(&self) -> &u32 { &self.id }
    /// #     fn position(&self) -> &str { &self.position }
    /// #     fn set_position(&mut self, position: &Position) { self.position = position.to_string(); }
    /// # }
    /// # let task = |id| Task { id, done: false, position: String::new() };
    /// # let stored = |id, position: &str| Task { id, done: false, position: position.to_string() };
    /// let list: LexicalList<Task> = LexicalList::new(Staquia::create('!', 'a', 'z', 5, 15, 0.15)?);
    /// assert_eq!(list.system().base(), 27);
    ///
    /// // Checks a stored string against the positions of the list
    /// let stored = list.system().forge("mmmmn")?;
    /// assert_eq!(stored.to_string(), "mmmmn!");
    /// # Ok::<(), staquia::Error<u32>>(())
    /// ```
    pub fn system(&self) -> &Staquia {
        &self.system
    }

    /// Gives an empty list another system, for example the one the startup of the app reads from its settings,
    /// before loading the stored rows with [`set`](Self::set). The positions of a list belong to its system, so a
    /// list with values keeps its own.
    ///
    /// ```
    /// # use staquia::{Item, LexicalError, LexicalList, Position, Staquia};
    /// # #[derive(Debug)]
    /// # struct Task { id: u32, position: String }
    /// # impl Item for Task {
    /// #     type Id = u32;
    /// #     fn id(&self) -> &u32 { &self.id }
    /// #     fn position(&self) -> &str { &self.position }
    /// #     fn set_position(&mut self, position: &Position) { self.position = position.to_string(); }
    /// # }
    /// # let task = |id| Task { id, position: String::new() };
    /// let mut list: LexicalList<Task> = LexicalList::new(Staquia::default());
    /// list.use_system(Staquia::create('!', 'a', 'z', 5, 15, 0.15)?)?;
    /// list.push(task(1))?;
    /// assert_eq!(list.first().map(|item| item.position().to_string()).as_deref(), Some("mmmmm!"));
    ///
    /// assert!(matches!(list.use_system(Staquia::ascii()), Err(LexicalError::NotEmpty)));
    /// # Ok::<(), staquia::Error<u32>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`LexicalError::NotEmpty`] if the list has values: the system doesn't change.
    pub fn use_system(&mut self, system: Staquia) -> Result<(), LexicalError<T::Id>> {
        if !self.items.is_empty() {
            return Err(LexicalError::NotEmpty);
        }
        self.system = system;
        Ok(())
    }
}
