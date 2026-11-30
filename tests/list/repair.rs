//! repair and destroy.

use super::*;

/// Should repair an exhausted gap changing only the items near it.
#[test]
fn lexical_list_repair() {
    let mut list = create(&(1..=40).collect::<Vec<_>>());
    let (previous, id) = exhaust(&mut list, 10, 11);
    let before = order(&list);
    let affected = list.repair(&previous).unwrap();
    assert!(
        !affected.is_empty() && affected.len() <= 17,
        "{} items changed.",
        affected.len()
    );
    for item in &affected {
        assert!(item.position().len() <= 6, "{}", item.position());
    }
    assert_links(&list, &before);
    list.move_to(&id, Some(&previous), Some(&11)).unwrap();
}

/// Should not change the positions that are already spaced.
#[test]
fn lexical_list_repair_spaced() {
    let ids: Vec<u32> = (1..=40).collect();
    let mut list = create(&ids);
    assert!(list.repair(&20).unwrap().is_empty());
    assert_links(&list, &ids);
}

/// Should stack the positions from the other side when the window reaches an end.
#[test]
fn lexical_list_repair_at_an_end() {
    let mut list = create(&(1..=20).collect::<Vec<_>>());
    let (previous, id) = exhaust(&mut list, 1, 2);
    let before = order(&list);
    let affected = list.repair(&previous).unwrap();
    assert!(!affected.is_empty());
    // Stacked with `previous` from the item after the window: every position is as short as possible
    for item in &affected {
        assert_eq!(item.position().len(), 5, "{}", item.position());
    }
    assert_links(&list, &before);
    list.move_to(&id, Some(&previous), Some(&2)).unwrap();
}

/// Should rebalance when the window covers the whole list.
#[test]
fn lexical_list_repair_whole_list() {
    let mut list = create(&[1, 2, 3]);
    list.move_to(&3, Some(&1), Some(&2)).unwrap();
    let affected = ids(&list.repair(&3).unwrap());
    assert_eq!(affected, [3, 2]);
    assert_links(&list, &[1, 3, 2]);
    for (index, id) in [1, 3, 2].iter().enumerate() {
        assert_eq!(
            list.find(id).unwrap().position().to_string(),
            position(index)
        );
    }
}

/// Should grow the window until the items fit.
#[test]
fn lexical_list_repair_reach() {
    let mut list = create(&(1..=40).collect::<Vec<_>>());
    let (previous, id) = exhaust(&mut list, 10, 11);
    let before = order(&list);
    list.repair_with(&previous, 0).unwrap();
    assert_links(&list, &before);
    list.move_to(&id, Some(&previous), Some(&11)).unwrap();
}

/// Should fail with 'not-found' when there is no item with the id.
#[test]
fn lexical_list_repair_not_found() {
    let mut list = create(&[1, 2]);
    assert_lexical_error(list.repair(&3), "not-found");
    assert_links(&list, &[1, 2]);
}

/// Should not change the list nor the objects when the system has no room to repair.
#[test]
fn lexical_list_repair_without_room() {
    let mut list = LexicalList::new(Staquia::create('!', 'a', 'c', 1, 3, 0.0).unwrap());
    list.set(vec![stored(1, "a!"), stored(2, "b!"), stored(3, "c!")])
        .unwrap();
    assert_lexical_error(list.repair(&2), "position");
    assert_links(&list, &[1, 2, 3]);
    assert_eq!(positions(&list), ["a!", "b!", "c!"]);
}

/// Should release every reference when destroyed (`clear` in Rust, the list frees its values when dropped).
#[test]
fn lexical_list_destroy() {
    let mut list = create(&[1, 2]);
    list.select(&1);
    list.clear();
    assert!(list.first().is_none());
    assert!(list.last().is_none());
    assert!(list.selected().is_none());
}
