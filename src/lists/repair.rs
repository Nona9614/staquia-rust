//! Spacing the positions again around one item.

use super::{LexicalItem, LexicalList};
use crate::{Item, LexicalError, Position};
use crate::{forger, spacer};

/// How many items [`LexicalList::repair`] takes on each side of the item at first.
///
/// ```
/// assert_eq!(staquia::DEFAULT_REACH, 8);
/// ```
pub const DEFAULT_REACH: usize = 8;

impl<T: Item> LexicalList<T> {
    /// Spaces again the positions around an item, keeping the order: a fast [`rebalance`](Self::rebalance)
    /// that only changes the items near it. Use it when an operation on that item returns a
    /// [`LexicalError::Position`] (the threshold or the overflow was reached), then try again.
    ///
    /// It is [`repair_with`](Self::repair_with) with a reach of [`DEFAULT_REACH`](crate::DEFAULT_REACH)
    /// items on each side.
    ///
    /// The returned items borrow the list, so copy out the rows to save (for example
    /// `.map(|item| item.value().clone())`) before the next change, such as the retried move.
    ///
    /// Returns the affected items: the ones whose position changed, to save them.
    ///
    /// ```
    /// # use staquia::{Item, LexicalError, LexicalList, Position, Staquia};
    /// # #[derive(Debug)]
    /// # struct Task { id: u32, done: bool, position: String }
    /// # impl Item for Task {
    /// #     type Id = u32;
    /// #     fn id(&self) -> &u32 { &self.id }
    /// #     fn position(&self) -> &str { &self.position }
    /// #     fn set_position(&mut self, position: &Position) { self.position = position.to_string(); }
    /// # }
    /// # let task = |id| Task { id, done: false, position: String::new() };
    /// let mut list = LexicalList::new(Staquia::create('!', 'a', 'z', 5, 15, 0.15)?);
    /// for id in 1..=40 {
    ///     list.push(task(id))?;
    /// }
    /// // Moves each new task right after the last moved one, into the same gap: the positions get longer
    /// let mut previous = 10;
    /// let (id, error) = loop {
    ///     let id = list.len() as u32 + 1;
    ///     list.push(task(id))?;
    ///     match list.move_to(&id, Some(&previous), Some(&11)) {
    ///         Ok(_) => previous = id,
    ///         Err(error) => break (id, error),
    ///     }
    /// };
    /// assert!(matches!(error, LexicalError::Position(_))); // that gap is exhausted
    ///
    /// let affected = list.repair(&previous)?;
    /// assert!(affected.len() <= 17); // only the items near it changed, save these
    /// list.move_to(&id, Some(&previous), Some(&11))?; // fits again
    /// # Ok::<(), staquia::Error<u32>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// - [`LexicalError::NotFound`] if there is no item with `id`.
    /// - [`LexicalError::Position`] if the system has no room for every item, the list is not changed.
    pub fn repair(&mut self, id: &T::Id) -> Result<Vec<&LexicalItem<T>>, LexicalError<T::Id>> {
        self.repair_with(id, DEFAULT_REACH)
    }

    /// Spaces again the positions around an item, keeping the order, starting with `reach` items on each
    /// side of it.
    ///
    /// The items of that window get new positions spread evenly between the two items around it, which don't
    /// change. When they don't fit at a short length (at most two digits longer than `N`), the reach is
    /// doubled and it tries again. A window that reaches an end of the list stacks its positions from the
    /// other side, and one that covers the whole list is a [`rebalance`](Self::rebalance). It is all or
    /// nothing: the positions are computed before anything changes.
    ///
    /// Returns the affected items: the ones whose position changed, to save them.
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
    /// # let mut list = LexicalList::new(Staquia::create('!', 'a', 'z', 5, 15, 0.15)?);
    /// # for id in 1..=40 {
    /// #     list.push(task(id))?;
    /// # }
    /// # let mut previous = 10;
    /// # let id = loop {
    /// #     let id = list.len() as u32 + 1;
    /// #     list.push(task(id))?;
    /// #     match list.move_to(&id, Some(&previous), Some(&11)) {
    /// #         Ok(_) => previous = id,
    /// #         Err(_) => break id,
    /// #     }
    /// # };
    /// // The gap between `previous` and 11 is exhausted: starts with 2 items on each side
    /// let affected = list.repair_with(&previous, 2)?;
    /// assert!(!affected.is_empty());
    /// list.move_to(&id, Some(&previous), Some(&11))?;
    /// # Ok::<(), staquia::Error<u32>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// - [`LexicalError::NotFound`] if there is no item with `id`.
    /// - [`LexicalError::Position`] if the system has no room for every item, the list is not changed.
    pub fn repair_with(
        &mut self,
        id: &T::Id,
        reach: usize,
    ) -> Result<Vec<&LexicalItem<T>>, LexicalError<T::Id>> {
        if !self.items.contains_key(id) {
            return Err(LexicalError::NotFound(id.clone()));
        }
        let mut reach = reach;
        let (ids, positions) = loop {
            let ids = self.window(id, reach);
            let left = ids
                .first()
                .and_then(|first| self.items.get(first))
                .and_then(|item| item.previous.as_ref())
                .and_then(|previous| self.items.get(previous))
                .map(|item| item.position);
            let right = ids
                .last()
                .and_then(|last| self.items.get(last))
                .and_then(|item| item.next.as_ref())
                .and_then(|next| self.items.get(next))
                .map(|item| item.position);
            if left.is_none() && right.is_none() {
                return self.rebalance();
            }
            if let Some(positions) = self.positions_between(left, right, ids.len()) {
                break (ids, positions);
            }
            reach = reach.saturating_mul(2).max(1);
        };
        let mut affected: Vec<T::Id> = Vec::new();
        for (id, position) in ids.iter().zip(positions) {
            let Some(item) = self.items.get_mut(id) else {
                continue;
            };
            if item.position != position {
                item.reposition(position);
                affected.push(id.clone());
            }
        }
        Ok(affected
            .iter()
            .filter_map(|id| self.items.get(id))
            .collect())
    }

    /// The ids of the item and of up to `reach` items on each side, in order.
    fn window(&self, id: &T::Id, reach: usize) -> Vec<T::Id> {
        let walk = |forward: bool| {
            let mut ids = Vec::new();
            let mut current = id;
            while ids.len() < reach {
                let neighbor = self.items.get(current).and_then(|item| {
                    if forward {
                        item.next.as_ref()
                    } else {
                        item.previous.as_ref()
                    }
                });
                let Some(neighbor) = neighbor else { break };
                ids.push(neighbor.clone());
                current = neighbor;
            }
            ids
        };
        let mut ids = walk(false);
        ids.reverse();
        ids.push(id.clone());
        ids.extend(walk(true));
        ids
    }

    /// `count` positions between two walls: spread between both, or stacked from the only one.
    fn positions_between(
        &self,
        left: Option<Position>,
        right: Option<Position>,
        count: usize,
    ) -> Option<Vec<Position>> {
        match (left, right) {
            (Some(left), Some(right)) => spacer::spread(self.system.system(), &left, &right, count),
            (None, Some(right)) => {
                let mut positions = Vec::with_capacity(count);
                let mut reference = right;
                for _ in 0..count {
                    reference = forger::previous(self.system.system(), &reference).ok()?;
                    positions.push(reference);
                }
                positions.reverse();
                Some(positions)
            }
            (Some(left), None) => {
                let mut positions = Vec::with_capacity(count);
                let mut reference = left;
                for _ in 0..count {
                    reference = forger::next(self.system.system(), &reference).ok()?;
                    positions.push(reference);
                }
                Some(positions)
            }
            (None, None) => None,
        }
    }
}
