//! The selected item of a list.

use super::{Item, LexicalItem, LexicalList};

impl<T: Item> LexicalList<T> {
    /// The selected item, see [`select`](Self::select). `None` when nothing is selected.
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
    /// assert!(list.selected().is_none());
    ///
    /// list.select(&1);
    /// assert_eq!(list.selected().map(|item| item.id()), Some(&1));
    /// # Ok::<(), staquia::Error<u32>>(())
    /// ```
    pub fn selected(&self) -> Option<&LexicalItem<T>> {
        self.selected.as_ref().and_then(|id| self.items.get(id))
    }

    /// Selects the item with this id and returns it, for example the item being dragged in a user interface.
    /// With an id that is not in the list, the selection is cleared and `None` is returned.
    ///
    /// The selection is cleared when the item is deleted, or when the list is [cleared](Self::clear) or
    /// replaced.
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
    /// assert!(list.select(&2).is_some());
    /// list.delete(&2)?;
    /// assert!(list.selected().is_none());
    /// # Ok::<(), staquia::Error<u32>>(())
    /// ```
    pub fn select(&mut self, id: &T::Id) -> Option<&LexicalItem<T>> {
        self.selected = self.items.contains_key(id).then(|| id.clone());
        self.selected()
    }

    /// Clears the selection.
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
    /// list.select(&1);
    ///
    /// list.deselect();
    /// assert!(list.selected().is_none());
    /// # Ok::<(), staquia::Error<u32>>(())
    /// ```
    pub fn deselect(&mut self) {
        self.selected = None;
    }
}
