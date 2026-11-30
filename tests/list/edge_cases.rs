//! Falsy ids, persistence and the threshold.

use super::*;

/// Should repair around an item with id 0.
#[test]
fn lexical_list_repair_zero_id() {
    let mut list = create(&[0, 1, 2]);
    list.move_to(&2, Some(&0), Some(&1)).unwrap();
    list.repair(&2).unwrap();
    assert_links(&list, &[0, 2, 1]);
}

/// Should delete the item after an item with id 0.
#[test]
fn lexical_list_delete_after_zero_id() {
    let mut list = create(&[0, 1, 2]);
    list.delete(&1).unwrap();
    assert_links(&list, &[0, 2]);
}

/// Should delete the item before an item with id 0.
#[test]
fn lexical_list_delete_before_zero_id() {
    let mut list = create(&[1, 2, 0]);
    list.delete(&2).unwrap();
    assert_links(&list, &[1, 0]);
}

/// Should move an item next to an item with id 0.
#[test]
fn lexical_list_move_around_zero_id() {
    let mut list = create(&[0, 1, 2]);
    list.move_to(&2, Some(&0), Some(&1)).unwrap();
    assert_links(&list, &[0, 2, 1]);
    list.move_to(&0, Some(&1), None).unwrap();
    assert_links(&list, &[2, 1, 0]);
}

/// Should work with string ids, including the empty string.
#[test]
fn lexical_list_string_ids() {
    struct Named {
        id: String,
        position: String,
    }
    impl Item for Named {
        type Id = String;
        fn id(&self) -> &String {
            &self.id
        }
        fn position(&self) -> &str {
            &self.position
        }
        fn set_position(&mut self, position: &Position) {
            self.position = position.to_string();
        }
    }
    let id = |id: &str| id.to_owned();
    let mut list: LexicalList<Named> = LexicalList::new(system());
    for name in ["", "a", "b", "c"] {
        list.push(Named {
            id: id(name),
            position: String::new(),
        })
        .unwrap();
    }
    list.delete(&id("a")).unwrap();
    list.move_to(&id(""), Some(&id("b")), Some(&id("c")))
        .unwrap();
    list.unshift(Named {
        id: id("d"),
        position: String::new(),
    })
    .unwrap();
    let order: Vec<&str> = list.iter().map(|item| item.id().as_str()).collect();
    assert_eq!(order, ["d", "b", "", "c"]);
    assert_eq!(list.first().unwrap().id(), "d");
    assert_eq!(list.last().unwrap().id(), "c");
    assert_eq!(list.find(&id("")).unwrap().previous(), Some(&id("b")));
    assert_eq!(list.find(&id("")).unwrap().next(), Some(&id("c")));
}

/// Should write the new position back into the wrapped object on move.
#[test]
fn lexical_list_move_writes_back() {
    let mut list = create(&[1, 2, 3]);
    let position = list
        .move_to(&3, Some(&1), Some(&2))
        .unwrap()
        .position()
        .to_string();
    assert_eq!(list.find(&3).unwrap().value().position, position);
}

/// Should write the new positions back into the wrapped objects on sort.
#[test]
fn lexical_list_sort_writes_back() {
    let mut list = create(&[1, 2, 3]);
    list.sort_by(|a, b| b.id.cmp(&a.id)).unwrap();
    for item in &list {
        assert_eq!(item.value().position, item.position().to_string());
    }
}

/// Should only change the position of the moved item.
#[test]
fn lexical_list_move_changes_single_position() {
    let mut list = create(&[1, 2, 3, 4, 5]);
    let stored = |list: &List| {
        (1..=5)
            .map(|id| list.find(&id).unwrap().value().position.clone())
            .collect::<Vec<_>>()
    };
    let moves: [(u32, Option<u32>, Option<u32>); 4] = [
        (5, Some(1), Some(2)), // 1 5 2 3 4
        (1, Some(4), None),    // 5 2 3 4 1
        (3, Some(4), Some(1)), // 5 2 4 3 1
        (2, None, Some(5)),    // 2 5 4 3 1
    ];
    for (id, previous, next) in moves {
        let before = stored(&list);
        list.move_to(&id, previous.as_ref(), next.as_ref()).unwrap();
        let after = stored(&list);
        for (index, other) in (1..=5).enumerate() {
            if other == id {
                assert_ne!(
                    after[index], before[index],
                    "The moved item (id: {id}) must change its position."
                );
            } else {
                assert_eq!(
                    after[index], before[index],
                    "The item (id: {other}) must keep its position when moving the item (id: {id})."
                );
            }
        }
    }
}

/// Should rebuild the same list from the stored positions sorted as strings.
#[test]
fn lexical_list_rebuild_from_stored_positions() {
    let mut list = create(&[1, 2, 3, 4, 5, 6]);
    list.move_to(&6, Some(&1), Some(&2)).unwrap(); // 1 6 2 3 4 5
    list.move_to(&2, None, Some(&1)).unwrap(); // 2 1 6 3 4 5
    list.unshift(value(7)).unwrap(); // 7 2 1 6 3 4 5
    list.delete(&4).unwrap(); // 7 2 1 6 3 5
    list.move_to(&7, Some(&3), Some(&5)).unwrap(); // 2 1 6 3 7 5
    list.move_to(&1, Some(&6), Some(&3)).unwrap(); // 2 6 1 3 7 5
    let expected = [2, 6, 1, 3, 7, 5];
    assert_links(&list, &expected);
    let mut records: Vec<Value> = list.iter().map(|item| item.value().clone()).collect();
    records.sort_by(|a, b| a.position.cmp(&b.position));
    let mut reloaded = new();
    reloaded.set(records).unwrap();
    assert_links(&reloaded, &expected);
}

/// Should fail without changes when a gap is exhausted and recover after sorting.
#[test]
fn lexical_list_threshold_and_rebalance() {
    let mut list = create(&[1, 2, 3]);
    let mut order = vec![1, 2, 3];
    let mut failure = None;
    for _ in 0..500 {
        let last = *list.last().unwrap().id();
        let first = *list.first().unwrap().id();
        let second = *list.first().unwrap().next().unwrap();
        let before = positions(&list);
        match list.move_to(&last, Some(&first), Some(&second)) {
            Err(error) => {
                assert_links(&list, &order);
                assert_eq!(
                    positions(&list),
                    before,
                    "A failed move must not change any position."
                );
                failure = Some(error);
                break;
            }
            Ok(_) => {
                order.retain(|id| *id != last);
                order.insert(1, last);
                assert_links(&list, &order);
            }
        }
    }
    let failure = failure.expect("The gap was never exhausted.");
    assert_eq!(kind(&failure), "position");
    sort_by_position(&mut list);
    assert_links(&list, &order);
    let last = *list.last().unwrap().id();
    let first = *list.first().unwrap().id();
    let second = *list.first().unwrap().next().unwrap();
    list.move_to(&last, Some(&first), Some(&second)).unwrap();
}

/// Should fail without changes when pushing past the end of N and recover after sorting.
#[test]
fn lexical_list_push_past_n_end() {
    let mut list = new();
    list.set(vec![stored(1, "zzzy")]).unwrap();
    list.push(value(2)).unwrap();
    assert_eq!(list.last().unwrap().position().to_string(), "zzzz!");
    assert_lexical_error(list.push(value(3)), "position");
    assert_links(&list, &[1, 2]);
    sort_by_position(&mut list);
    list.push(value(3)).unwrap();
    assert_links(&list, &[1, 2, 3]);
}

/// Should fail without changes when unshifting past the start of N and recover after sorting.
#[test]
fn lexical_list_unshift_past_n_start() {
    let mut list = new();
    list.set(vec![stored(1, "!!!a")]).unwrap();
    list.unshift(value(2)).unwrap();
    assert_eq!(list.first().unwrap().position().to_string(), "!!!!!");
    assert_lexical_error(list.unshift(value(3)), "position");
    assert_links(&list, &[2, 1]);
    sort_by_position(&mut list);
    list.unshift(value(3)).unwrap();
    assert_links(&list, &[3, 2, 1]);
}
