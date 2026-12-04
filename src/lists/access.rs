//! Creating a list and reading its items: by id, by index, the first and the last.

use super::{Item, LexicalItem, LexicalList};
use crate::Staquia;
use core::fmt;
use std::collections::HashMap;

impl<T: Item> LexicalList<T> {
    /// Creates an empty list that creates the positions with this system.
    ///
    /// Every list needs its own copy of the system (it is a small `Copy` value). Use the same configuration for
    /// every list whose positions are stored together.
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
    pub fn new(system: Staquia) -> Self {
        Self {
            system,
            items: HashMap::new(),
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

    /// The number of items.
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
    /// list.push(task(1))?;
    /// list.push(task(2))?;
    /// assert_eq!(list.len(), 2);
    /// # Ok::<(), staquia::Error<u32>>(())
    /// ```
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether the list has no items.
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
    /// list.push(task(1))?;
    /// assert!(!list.is_empty());
    /// # Ok::<(), staquia::Error<u32>>(())
    /// ```
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The first item, the one with the smallest position. `None` when the list is empty.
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
    /// assert!(list.first().is_none());
    ///
    /// list.push(task(1))?;
    /// list.unshift(task(2))?;
    /// assert_eq!(list.first().map(|item| item.id()), Some(&2));
    /// # Ok::<(), staquia::Error<u32>>(())
    /// ```
    pub fn first(&self) -> Option<&LexicalItem<T>> {
        self.first.as_ref().and_then(|id| self.items.get(id))
    }

    /// The last item, the one with the largest position. `None` when the list is empty.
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
    /// list.push(task(1))?;
    /// list.push(task(2))?;
    /// assert_eq!(list.last().map(|item| item.id()), Some(&2));
    /// # Ok::<(), staquia::Error<u32>>(())
    /// ```
    pub fn last(&self) -> Option<&LexicalItem<T>> {
        self.last.as_ref().and_then(|id| self.items.get(id))
    }

    /// The item with this id, with its position and neighbors. `None` if there is no such item.
    ///
    /// Finding by id is a hash map lookup, it doesn't walk the list.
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
    /// list.push(task(1))?;
    /// list.push(task(2))?;
    ///
    /// match list.find(&2) {
    ///     Some(item) => {
    ///         assert_eq!(item.position().to_string(), "mmmmn!");
    ///         assert_eq!(item.previous(), Some(&1));
    ///     }
    ///     None => println!("The item 2 is not in the list"),
    /// }
    /// assert!(list.find(&9).is_none());
    /// # Ok::<(), staquia::Error<u32>>(())
    /// ```
    pub fn find(&self, id: &T::Id) -> Option<&LexicalItem<T>> {
        self.items.get(id)
    }

    /// The value with this id, to change it in place (for example its title or state).
    ///
    /// Don't change its id or its position: the list would not know about it. Use
    /// [`move_to`](Self::move_to) to change the order.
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
    /// list.push(task(1))?;
    ///
    /// if let Some(task) = list.find_mut(&1) {
    ///     task.done = true;
    /// }
    /// assert!(list.find(&1).is_some_and(|item| item.value().done));
    /// # Ok::<(), staquia::Error<u32>>(())
    /// ```
    pub fn find_mut(&mut self, id: &T::Id) -> Option<&mut T> {
        self.items.get_mut(id).map(|item| &mut item.value)
    }

    /// Whether there is an item with this id.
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
    /// list.push(task(1))?;
    /// assert!(list.contains(&1));
    /// assert!(!list.contains(&2));
    /// # Ok::<(), staquia::Error<u32>>(())
    /// ```
    pub fn contains(&self, id: &T::Id) -> bool {
        self.items.contains_key(id)
    }

    /// The item at this index in the order of the list, `None` past the end.
    ///
    /// It walks the list from the first item, so it takes `O(index)` steps; use [`find`](Self::find) when the
    /// id is known.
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
    /// list.push(task(1))?;
    /// list.push(task(2))?;
    /// list.unshift(task(3))?; // 3, 1, 2
    ///
    /// assert_eq!(list.at(0).map(|item| item.id()), Some(&3));
    /// assert_eq!(list.at(2).map(|item| item.id()), Some(&2));
    /// assert!(list.at(3).is_none());
    /// # Ok::<(), staquia::Error<u32>>(())
    /// ```
    pub fn at(&self, index: usize) -> Option<&LexicalItem<T>> {
        self.iter().nth(index)
    }
}

impl<T: Item + fmt::Debug> fmt::Debug for LexicalList<T>
where
    T::Id: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}
