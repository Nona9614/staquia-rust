//! Randomized operations and the integrity of the links.

use super::*;

/// Should keep the list consistent against a reference array on random operations.
#[test]
fn lexical_list_randomized() {
    let mut random = Random(0x5eed);
    let mut list = new();
    let mut reference: Vec<u32> = Vec::new();
    let mut next_id = 0;
    for step in 0..400 {
        let roll = random.next();
        let operation;
        if reference.len() < 2 || roll < 0.25 {
            operation = "push";
            list.push(value(next_id)).unwrap();
            reference.push(next_id);
            next_id += 1;
        } else if roll < 0.45 {
            operation = "unshift";
            list.unshift(value(next_id)).unwrap();
            reference.insert(0, next_id);
            next_id += 1;
        } else if roll < 0.6 {
            operation = "delete";
            let id = random.pick(&reference);
            list.delete(&id).unwrap();
            reference.retain(|other| *other != id);
        } else {
            operation = "move";
            let id = random.pick(&reference);
            let others: Vec<u32> = reference
                .iter()
                .copied()
                .filter(|other| *other != id)
                .collect();
            let gap = (random.next() * (others.len() + 1) as f64) as usize;
            let previous = gap.checked_sub(1).map(|k| others[k]);
            let next = others.get(gap).copied();
            match list.move_to(&id, previous.as_ref(), next.as_ref()) {
                Err(error) => {
                    assert_eq!(
                        kind(&error),
                        "position",
                        "Step {step}: unexpected '{error}'."
                    );
                    assert_links(&list, &reference);
                    sort_by_position(&mut list);
                }
                Ok(_) => {
                    reference = others[..gap]
                        .iter()
                        .copied()
                        .chain([id])
                        .chain(others[gap..].iter().copied())
                        .collect();
                }
            }
        }
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            assert_links(&list, &reference)
        }));
        assert!(result.is_ok(), "Step {step} ({operation}) broke the list.");
    }
}

/// Should reject pushing an id that already exists.
#[test]
fn lexical_list_push_duplicate_id() {
    let mut list = create(&[1, 2]);
    assert_lexical_error(list.push(value(1)), "duplicate-id");
    assert_links(&list, &[1, 2]);
}

/// Should reject unshifting an id that already exists.
#[test]
fn lexical_list_unshift_duplicate_id() {
    let mut list = create(&[1, 2]);
    assert_lexical_error(list.unshift(value(2)), "duplicate-id");
    assert_links(&list, &[1, 2]);
}

/// Should reject setting an array with duplicated ids keeping the current content.
#[test]
fn lexical_list_set_duplicate_id() {
    let mut list = create(&[1, 2]);
    assert_lexical_error(
        list.set(vec![stored(7, "aaaa"), stored(7, "bbbb")]),
        "duplicate-id",
    );
    assert_links(&list, &[1, 2]);
}

/// Should accept an id again once its item was deleted.
#[test]
fn lexical_list_reuse_deleted_id() {
    let mut list = create(&[1, 2]);
    list.delete(&1).unwrap();
    list.push(value(1)).unwrap();
    assert_links(&list, &[2, 1]);
}

/// Should clear the selection when the selected item is deleted.
#[test]
fn lexical_list_delete_clears_selection() {
    let mut list = create(&[1, 2]);
    list.select(&2);
    list.delete(&2).unwrap();
    assert!(list.selected().is_none());
}

/// Should keep the selection when another item is deleted.
#[test]
fn lexical_list_delete_keeps_other_selection() {
    let mut list = create(&[1, 2]);
    list.select(&2);
    list.delete(&1).unwrap();
    assert_eq!(list.selected().map(|item| *item.id()), Some(2));
}

/// Should clear the selection when the list is cleared or replaced.
#[test]
fn lexical_list_clear_and_set_clear_selection() {
    let mut list = create(&[1, 2]);
    list.select(&1);
    list.clear();
    assert!(
        list.selected().is_none(),
        "clear() must remove the selection."
    );
    list.push(value(1)).unwrap();
    list.select(&1);
    list.set(vec![stored(1, "aaaa")]).unwrap();
    assert!(
        list.selected().is_none(),
        "set() must remove the selection."
    );
}
