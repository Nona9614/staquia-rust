//! find, at and delete.

use super::*;

/// Should find existing items and return undefined for missing ones.
#[test]
fn lexical_list_find() {
    let list = create(&[1, 2, 3]);
    assert_eq!(list.find(&2).map(|item| *item.id()), Some(2));
    assert!(list.find(&4).is_none());
}

/// Should select an item and clear the selection with a missing id.
#[test]
fn lexical_list_select() {
    let mut list = create(&[1, 2, 3]);
    list.select(&2);
    assert_eq!(list.selected().map(|item| *item.id()), Some(2));
    list.select(&4);
    assert!(list.selected().is_none());
    list.select(&1);
    list.deselect();
    assert!(list.selected().is_none());
}

/// Should return the item at the given index.
#[test]
fn lexical_list_at() {
    let list = create(&[10, 20, 30]);
    assert_eq!(list.at(0).map(|item| *item.id()), Some(10));
    assert_eq!(list.at(1).map(|item| *item.id()), Some(20));
    assert_eq!(list.at(2).map(|item| *item.id()), Some(30));
    // JavaScript also accepts numeric strings, in Rust the index is a `usize`
    assert_eq!(
        "1".parse()
            .ok()
            .and_then(|index| list.at(index))
            .map(|item| *item.id()),
        Some(20)
    );
}

/// Should return undefined for invalid or out of bounds indexes.
#[test]
fn lexical_list_at_out_of_bounds() {
    let list = create(&[10, 20, 30]);
    assert!(list.at(3).is_none());
    assert!(list.at(usize::MAX).is_none());
    assert!(
        "abc"
            .parse::<usize>()
            .ok()
            .and_then(|index| list.at(index))
            .is_none()
    );
    assert!(
        "-1".parse::<usize>()
            .ok()
            .and_then(|index| list.at(index))
            .is_none()
    );
}

/// Should fail to delete an item that does not exist.
#[test]
fn lexical_list_delete_missing() {
    let mut list = create(&[1, 2]);
    assert_lexical_error(list.delete(&3), "not-found");
    assert_links(&list, &[1, 2]);
}

/// Should fail to delete using a null id. Rust ids can't be null: the closest is an id that was never added.
#[test]
fn lexical_list_delete_null_id() {
    let mut list = create(&[1, 2]);
    assert_lexical_error(list.delete(&0), "not-found");
    assert_links(&list, &[1, 2]);
}

/// Should delete the only item leaving the list empty.
#[test]
fn lexical_list_delete_only_item() {
    let mut list = create(&[1]);
    list.delete(&1).unwrap();
    assert_links(&list, &[]);
}

/// Should delete the first item and promote the next one as first.
#[test]
fn lexical_list_delete_first() {
    let mut list = create(&[1, 2, 3]);
    list.delete(&1).unwrap();
    assert_links(&list, &[2, 3]);
}

/// Should delete the last item and promote the previous one as last.
#[test]
fn lexical_list_delete_last() {
    let mut list = create(&[1, 2, 3]);
    list.delete(&3).unwrap();
    assert_links(&list, &[1, 2]);
}

/// Should delete a middle item and link its neighbors.
#[test]
fn lexical_list_delete_middle() {
    let mut list = create(&[1, 2, 3]);
    list.delete(&2).unwrap();
    assert_links(&list, &[1, 3]);
}

/// Should delete every item one by one.
#[test]
fn lexical_list_delete_all() {
    let mut list = create(&[1, 2, 3, 4, 5]);
    let mut remaining = vec![1, 2, 3, 4, 5];
    for id in [3, 1, 5, 2, 4] {
        list.delete(&id).unwrap();
        remaining.retain(|other| *other != id);
        assert_links(&list, &remaining);
    }
}

/// Should not delete the same item twice.
#[test]
fn lexical_list_delete_twice() {
    let mut list = create(&[1, 2]);
    list.delete(&1).unwrap();
    assert_lexical_error(list.delete(&1), "not-found");
    assert_links(&list, &[2]);
}

/// Should keep appending after the new last item once the tail is deleted.
#[test]
fn lexical_list_push_after_delete() {
    let mut list = create(&[1, 2, 3]);
    list.delete(&3).unwrap();
    let item = list.push(value(4)).unwrap();
    assert_eq!(item.position().to_string(), position(2));
    assert_links(&list, &[1, 2, 4]);
}

/// Should accept new items after the list was emptied.
#[test]
fn lexical_list_push_after_emptied() {
    let mut list = create(&[1, 2]);
    list.delete(&1).unwrap();
    list.delete(&2).unwrap();
    list.push(value(3)).unwrap();
    list.push(value(4)).unwrap();
    assert_links(&list, &[3, 4]);
}
