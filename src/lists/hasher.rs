//! The hasher of the items of a list, which lets [`LexicalList::new`] run in a `const`.

use std::collections::HashMap;
use std::hash::{BuildHasher, DefaultHasher, RandomState};

use super::{Item, LexicalList};

/// The hasher of the items. `RandomState` (the `HashMap` default) seeds itself with random keys when the program
/// runs, so a map using it can't be built in a `const`. A list starts `Fixed`, and moves to a `Random` hasher the
/// first time a value is added, before any id is stored: a list with values has the same protection against
/// chosen colliding ids as a `HashMap::new()`.
#[derive(Clone, Debug)]
pub(crate) enum ListHasher {
    /// No random keys: buildable in a `const`, used only while the list is empty.
    Fixed,
    /// The random keys of a `HashMap::new()`.
    Random(RandomState),
}

impl BuildHasher for ListHasher {
    type Hasher = DefaultHasher;

    fn build_hasher(&self) -> DefaultHasher {
        match self {
            Self::Fixed => DefaultHasher::new(),
            Self::Random(state) => state.build_hasher(),
        }
    }
}

impl<T: Item> LexicalList<T> {
    /// Gives the items random hash keys if they still have the fixed ones; only while there are none, so no stored
    /// id is lost. Called before a value is added.
    pub(super) fn seed(&mut self) {
        if self.items.is_empty() && matches!(self.items.hasher(), ListHasher::Fixed) {
            self.items = HashMap::with_hasher(ListHasher::Random(RandomState::new()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{LexicalList, ListHasher};
    use crate::{Item, Position, Staquia};

    struct Task(u32, String);

    impl Item for Task {
        type Id = u32;
        fn id(&self) -> &u32 {
            &self.0
        }
        fn position(&self) -> &str {
            &self.1
        }
        fn set_position(&mut self, position: &Position) {
            self.1 = position.to_string();
        }
    }

    fn fixed(list: &LexicalList<Task>) -> bool {
        matches!(list.items.hasher(), ListHasher::Fixed)
    }

    fn list() -> LexicalList<Task> {
        LexicalList::new(Staquia::alphabet())
    }

    #[test]
    fn the_fixed_keys_last_until_the_first_value() {
        let mut pushed = list();
        assert!(fixed(&pushed));
        assert!(pushed.push(Task(1, String::new())).is_ok());
        assert!(!fixed(&pushed));

        let mut unshifted = list();
        assert!(unshifted.unshift(Task(1, String::new())).is_ok());
        assert!(!fixed(&unshifted));

        let mut set = list();
        assert!(set.set_untrusted(vec![Task(1, String::new())]).is_ok());
        assert!(!fixed(&set));
    }

    #[test]
    fn a_failed_set_keeps_the_list_untouched() {
        let mut list = list();
        assert!(list.set(vec![Task(1, "not a position".into())]).is_err());
        assert!(fixed(&list) && list.is_empty());
    }
}
