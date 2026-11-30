//! The positions just before the first item and just after the last one.

use super::{Item, LexicalList};
use crate::{Position, PositionError};

impl<T: Item> LexicalList<T> {
    /// The position a new item would get at the start of the list (the start position when it is empty),
    /// without changing the list. [`unshift`](Self::unshift) uses it.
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
    /// assert_eq!(list.head()?.to_string(), "mmmmm!");
    ///
    /// list.push(task(1))?;
    /// assert_eq!(list.head()?.to_string(), "mmmml!");
    /// # Ok::<(), staquia::Error<u32>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The errors of [`Staquia::previous`](crate::Staquia::previous) (or [`Staquia::start`](crate::Staquia::start) when the list is empty), for example
    /// [`PositionError::EdgeReached`] when the first item already has the first value of `N`.
    pub fn head(&self) -> Result<Position, PositionError> {
        match self.first() {
            Some(first) => self.system.previous(&first.position),
            None => self.system.start(),
        }
    }

    /// The position a new item would get at the end of the list (the start position when it is empty),
    /// without changing the list. [`push`](Self::push) uses it.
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
    /// assert_eq!(list.tail()?.to_string(), "mmmmm!");
    ///
    /// list.push(task(1))?;
    /// assert_eq!(list.tail()?.to_string(), "mmmmn!");
    /// # Ok::<(), staquia::Error<u32>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The errors of [`Staquia::next`](crate::Staquia::next) (or [`Staquia::start`](crate::Staquia::start) when the list is empty), for example
    /// [`PositionError::EdgeReached`] when the last item already has the last value of `N`.
    pub fn tail(&self) -> Result<Position, PositionError> {
        match self.last() {
            Some(last) => self.system.next(&last.position),
            None => self.system.start(),
        }
    }
}
