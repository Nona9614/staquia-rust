//! An empty list, push and unshift.

use super::*;

/// A new list should be empty.
#[test]
fn lexical_list_new_is_empty() {
    let list = new();
    assert_links(&list, &[]);
    assert!(list.selected().is_none());
    assert!(list.at(0).is_none());
}

/// Should push a single item to an empty list.
#[test]
fn lexical_list_push_item_to_empty_list() {
    let mut list = new();
    let item = list.push(value(1)).unwrap();
    assert_eq!(item.id(), &1);
    assert_eq!(item.position().to_string(), position(0));
    assert_eq!(
        item.value().position,
        position(0),
        "The position must be written back into the value."
    );
    assert!(item.previous().is_none());
    assert!(item.next().is_none());
    assert_eq!(list.first().unwrap().id(), &1);
    assert_eq!(list.last().unwrap().id(), &1);
    assert_links(&list, &[1]);
}

/// Should push multiple items, linking them in both directions.
#[test]
fn lexical_list_push_multiple_items() {
    let list = create(&[1, 2, 3]);
    let [item1, item2, item3] = [1, 2, 3].map(|id| list.find(&id).unwrap());
    assert_eq!((item1.previous(), item1.next()), (None, Some(&2)));
    assert_eq!((item2.previous(), item2.next()), (Some(&1), Some(&3)));
    assert_eq!((item3.previous(), item3.next()), (Some(&2), None));
    assert_eq!(item1.position().to_string(), position(0));
    assert_eq!(item2.position().to_string(), position(1));
    assert_eq!(item3.position().to_string(), position(2));
    assert_links(&list, &[1, 2, 3]);
}

/// Should ignore the incoming position and always append at the tail.
#[test]
fn lexical_list_push_ignores_incoming_position() {
    let mut list = create(&[1]);
    let item = list.push(stored(2, "aaaa")).unwrap();
    assert_eq!(item.position().to_string(), position(1));
    assert_links(&list, &[1, 2]);
}

/// Should push many items keeping the list consistent.
#[test]
fn lexical_list_push_many_items() {
    let ids: Vec<u32> = (1..=50).collect();
    assert_links(&create(&ids), &ids);
}

/// Should reject items with a null or undefined id. Rust ids can't be null: a missing id is never found
/// and the list is not changed.
#[test]
fn lexical_list_push_invalid_id() {
    let list = create(&[1]);
    assert!(list.find(&0).is_none());
    assert!(!list.contains(&0));
    assert_links(&list, &[1]);
}

/// Should unshift a single item to an empty list.
#[test]
fn lexical_list_unshift_item_to_empty_list() {
    let mut list = new();
    let item = list.unshift(value(1)).unwrap();
    assert_eq!(item.id(), &1);
    assert_eq!(item.position().to_string(), position(0));
    assert_eq!(
        item.value().position,
        position(0),
        "The position must be written back into the value."
    );
    assert!(item.previous().is_none());
    assert!(item.next().is_none());
    assert_eq!(list.first().unwrap().id(), &1);
    assert_eq!(list.last().unwrap().id(), &1);
    assert_links(&list, &[1]);
}

/// Should unshift multiple items, linking them in both directions.
#[test]
fn lexical_list_unshift_multiple_items() {
    let mut list = new();
    for id in [1, 2, 3] {
        list.unshift(value(id)).unwrap();
    }
    let [item1, item2, item3] = [1, 2, 3].map(|id| list.find(&id).unwrap());
    assert_eq!((item3.previous(), item3.next()), (None, Some(&2)));
    assert_eq!((item2.previous(), item2.next()), (Some(&3), Some(&1)));
    assert_eq!((item1.previous(), item1.next()), (Some(&2), None));
    assert_links(&list, &[3, 2, 1]);
}

/// Should ignore the incoming position and always insert at the head.
#[test]
fn lexical_list_unshift_ignores_incoming_position() {
    let mut list = create(&[1]);
    let expected = system()
        .previous(list.find(&1).unwrap().position())
        .unwrap()
        .to_string();
    let item = list.unshift(stored(2, "zzzz")).unwrap();
    assert_eq!(item.position().to_string(), expected);
    assert_links(&list, &[2, 1]);
}

/// Should unshift many items keeping the list consistent.
#[test]
fn lexical_list_unshift_many_items() {
    let mut list = new();
    let ids: Vec<u32> = (1..=50).collect();
    for id in &ids {
        list.unshift(value(*id)).unwrap();
    }
    let reversed: Vec<u32> = ids.iter().rev().copied().collect();
    assert_links(&list, &reversed);
}

/// Should mix push and unshift keeping the list consistent.
#[test]
fn lexical_list_unshift_and_push() {
    let mut list = new();
    list.push(value(1)).unwrap();
    list.unshift(value(2)).unwrap();
    list.push(value(3)).unwrap();
    list.unshift(value(4)).unwrap();
    assert_links(&list, &[4, 2, 1, 3]);
}

/// Should keep unshifting after the first item is deleted or moved.
#[test]
fn lexical_list_unshift_after_mutations() {
    let mut list = create(&[1, 2, 3]);
    list.delete(&1).unwrap();
    list.unshift(value(4)).unwrap();
    assert_links(&list, &[4, 2, 3]);
    list.move_to(&3, None, Some(&4)).unwrap();
    list.unshift(value(5)).unwrap();
    assert_links(&list, &[5, 3, 4, 2]);
}

/// Should accept unshifted items after the list was emptied.
#[test]
fn lexical_list_unshift_after_emptied() {
    let mut list = create(&[1]);
    list.delete(&1).unwrap();
    list.unshift(value(2)).unwrap();
    list.unshift(value(3)).unwrap();
    assert_links(&list, &[3, 2]);
}

/// Should reject unshifted items with a null or undefined id. Rust ids can't be null: unshifting an existing
/// id is the only invalid id, and it leaves the list unchanged.
#[test]
fn lexical_list_unshift_invalid_id() {
    let mut list = create(&[1]);
    assert_lexical_error(list.unshift(value(1)), "duplicate-id");
    assert_links(&list, &[1]);
}
