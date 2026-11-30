//! The Rust-only API of `LexicalList` (`Rejected`, `find_mut`, `rebalance`, transactional `sort_by`),
//! complementing the port of the JavaScript `lexical-list.spec.ts` in `list.rs`.

mod spacing;
mod values;

use staquia::{Item, LexicalError, LexicalList, Position, PositionError, Staquia};

#[derive(Debug, Clone, PartialEq)]
struct Task {
    id: u32,
    title: &'static str,
    position: String,
}

impl Item for Task {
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

fn task(id: u32) -> Task {
    Task {
        id,
        title: "",
        position: String::new(),
    }
}

fn stored(id: u32, position: &str) -> Task {
    Task {
        id,
        title: "",
        position: position.to_owned(),
    }
}

fn system() -> Staquia {
    Staquia::create('!', 'a', 'z', 5, 15, 0.15).unwrap()
}

fn list(ids: &[u32]) -> LexicalList<Task> {
    let mut list = LexicalList::new(system());
    for id in ids {
        list.push(task(*id)).unwrap();
    }
    list
}

fn order(list: &LexicalList<Task>) -> Vec<u32> {
    list.iter().map(|item| item.value().id).collect()
}

/// The links in both directions agree with the iteration order.
fn assert_consistent(list: &LexicalList<Task>) {
    let items: Vec<_> = list.iter().collect();
    assert_eq!(items.len(), list.len());
    for (k, item) in items.iter().enumerate() {
        assert_eq!(item.previous(), k.checked_sub(1).map(|k| items[k].id()));
        assert_eq!(item.next(), items.get(k + 1).map(|next| next.id()));
        assert_eq!(item.value().position, item.position().to_string());
        if k > 0 {
            assert!(items[k - 1].position() < item.position());
        }
    }
    assert_eq!(
        list.first().map(|item| item.id()),
        items.first().map(|item| item.id())
    );
    assert_eq!(
        list.last().map(|item| item.id()),
        items.last().map(|item| item.id())
    );
}
