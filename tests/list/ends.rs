//! The head and tail positions.

use super::*;

/// The head of an empty list should be the start position.
#[test]
fn lexical_list_head_of_empty_list() {
    assert_eq!(new().head().unwrap().to_string(), position(0));
}

/// The head should be the position before the first item.
#[test]
fn lexical_list_head_before_first() {
    assert_head(&create(&[1, 2]));
}

/// The head should be before a single item.
#[test]
fn lexical_list_head_single_item() {
    assert_head(&create(&[1]));
}

/// The head should be based on the positions given to set.
#[test]
fn lexical_list_head_after_set() {
    let mut list = new();
    list.set(vec![stored(1, "bbbb"), stored(2, "cccc")])
        .unwrap();
    assert_head(&list);
}

/// The head should follow the new first item after a delete.
#[test]
fn lexical_list_head_after_delete() {
    let mut list = create(&[1, 2, 3]);
    list.delete(&1).unwrap();
    assert_links(&list, &[2, 3]);
    assert_head(&list);
}

/// The head should follow the new first item after moves.
#[test]
fn lexical_list_head_after_move() {
    let mut list = create(&[1, 2, 3]);
    list.move_to(&3, None, Some(&1)).unwrap();
    assert_links(&list, &[3, 1, 2]);
    assert_head(&list);
    list.move_to(&3, Some(&2), None).unwrap();
    assert_links(&list, &[1, 2, 3]);
    assert_head(&list);
}

/// The head should not modify the list.
#[test]
fn lexical_list_head_is_read_only() {
    let list = create(&[1, 2, 3]);
    let before = positions(&list);
    list.head().unwrap();
    list.head().unwrap();
    assert_links(&list, &[1, 2, 3]);
    assert_eq!(positions(&list), before);
}

/// The tail of an empty list should be the start position.
#[test]
fn lexical_list_tail_of_empty_list() {
    assert_eq!(new().tail().unwrap().to_string(), position(0));
}

/// The tail should be the position after the last item.
#[test]
fn lexical_list_tail_after_last() {
    let list = create(&[1, 2]);
    assert_eq!(list.tail().unwrap().to_string(), position(2));
    assert_tail(&list);
}

/// The tail should be after a single item.
#[test]
fn lexical_list_tail_single_item() {
    assert_tail(&create(&[1]));
}

/// The tail should be based on the positions given to set.
#[test]
fn lexical_list_tail_after_set() {
    let mut list = new();
    list.set(vec![stored(1, "bbbb"), stored(2, "cccc")])
        .unwrap();
    assert_tail(&list);
}

/// The tail should follow the new last item after a delete.
#[test]
fn lexical_list_tail_after_delete() {
    let mut list = create(&[1, 2, 3]);
    list.delete(&3).unwrap();
    assert_links(&list, &[1, 2]);
    assert_tail(&list);
}

/// The tail should follow the new last item after moves.
#[test]
fn lexical_list_tail_after_move() {
    let mut list = create(&[1, 2, 3]);
    list.move_to(&1, Some(&3), None).unwrap();
    assert_links(&list, &[2, 3, 1]);
    assert_tail(&list);
    list.move_to(&1, None, Some(&2)).unwrap();
    assert_links(&list, &[1, 2, 3]);
    assert_tail(&list);
}

/// The tail should not modify the list.
#[test]
fn lexical_list_tail_is_read_only() {
    let list = create(&[1, 2, 3]);
    let before = positions(&list);
    list.tail().unwrap();
    list.tail().unwrap();
    assert_links(&list, &[1, 2, 3]);
    assert_eq!(positions(&list), before);
}
