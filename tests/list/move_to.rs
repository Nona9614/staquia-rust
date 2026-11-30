//! Moving items.

use super::*;

/// Should fail to move an item that does not exist.
#[test]
fn lexical_list_move_missing() {
    let mut list = create(&[1, 2]);
    assert_lexical_error(list.move_to(&3, Some(&1), Some(&2)), "not-found");
    assert_links(&list, &[1, 2]);
}

/// Should fail to move when no neighbor is provided.
#[test]
fn lexical_list_move_without_neighbors() {
    let mut list = create(&[1, 2]);
    assert_lexical_error(list.move_to(&1, None, None), "position");
    assert_links(&list, &[1, 2]);
}

/// Should fail to move when a provided neighbor does not exist.
#[test]
fn lexical_list_move_missing_neighbor() {
    let mut list = create(&[1, 2, 3]);
    assert_lexical_error(list.move_to(&1, Some(&5), Some(&6)), "not-found");
    assert_lexical_error(list.move_to(&1, Some(&3), Some(&6)), "not-found");
    assert_lexical_error(list.move_to(&3, Some(&5), Some(&1)), "not-found");
    assert_links(&list, &[1, 2, 3]);
}

/// Should fail to move an item next to itself.
#[test]
fn lexical_list_move_next_to_itself() {
    let mut list = create(&[1, 2, 3]);
    assert_lexical_error(list.move_to(&2, Some(&2), Some(&3)), "not-adjacent");
    assert_lexical_error(list.move_to(&2, Some(&1), Some(&2)), "not-adjacent");
    assert_links(&list, &[1, 2, 3]);
}

/// Should fail to move between two items that are not adjacent.
#[test]
fn lexical_list_move_not_adjacent() {
    let mut list = create(&[1, 2, 3, 4]);
    let before = positions(&list);
    assert_lexical_error(list.move_to(&4, Some(&1), Some(&3)), "not-adjacent");
    assert_lexical_error(list.move_to(&1, Some(&4), Some(&2)), "not-adjacent");
    assert_lexical_error(list.move_to(&2, Some(&3), Some(&1)), "not-adjacent");
    assert_links(&list, &[1, 2, 3, 4]);
    assert_eq!(
        positions(&list),
        before,
        "A failed move must not change any position."
    );
}

/// Should fail to move to an end when the single neighbor is not at that end.
#[test]
fn lexical_list_move_single_neighbor_not_at_end() {
    let mut list = create(&[1, 2, 3]);
    assert_lexical_error(list.move_to(&3, Some(&1), None), "not-adjacent");
    assert_lexical_error(list.move_to(&1, None, Some(&3)), "not-adjacent");
    assert_links(&list, &[1, 2, 3]);
}

/// Should accept neighbors that are only adjacent once the item is unlinked.
#[test]
fn lexical_list_move_adjacent_after_unlink() {
    let mut list = create(&[1, 2, 3, 4]);
    list.move_to(&2, Some(&3), Some(&4)).unwrap();
    assert_links(&list, &[1, 3, 2, 4]);
    let mut other = create(&[1, 2, 3]);
    other.move_to(&1, Some(&3), None).unwrap();
    assert_links(&other, &[2, 3, 1]);
}

/// Should not change anything when moving an item to its current place.
#[test]
fn lexical_list_move_same_place() {
    let mut list = create(&[1, 2, 3]);
    let position = list.find(&2).unwrap().position().to_string();
    list.move_to(&2, Some(&1), Some(&3)).unwrap();
    list.move_to(&1, None, Some(&2)).unwrap();
    list.move_to(&3, Some(&2), None).unwrap();
    assert_eq!(
        list.find(&2).unwrap().position().to_string(),
        position,
        "The position must not change."
    );
    assert_links(&list, &[1, 2, 3]);
}

/// Should treat null neighbor ids as no neighbor (`None` in Rust).
#[test]
fn lexical_list_move_null_neighbors() {
    let mut list = create(&[1, 2, 3]);
    list.move_to(&3, None, Some(&1)).unwrap();
    assert_links(&list, &[3, 1, 2]);
    list.move_to(&3, Some(&2), None).unwrap();
    assert_links(&list, &[1, 2, 3]);
}

/// Should move the last item to the front.
#[test]
fn lexical_list_move_last_to_front() {
    let mut list = create(&[1, 2, 3]);
    let item = list.move_to(&3, None, Some(&1)).unwrap();
    assert_eq!((item.previous(), item.next()), (None, Some(&1)));
    assert_links(&list, &[3, 1, 2]);
}

/// Should move the first item to the end.
#[test]
fn lexical_list_move_first_to_end() {
    let mut list = create(&[1, 2, 3]);
    let item = list.move_to(&1, Some(&3), None).unwrap();
    assert_eq!((item.previous(), item.next()), (Some(&3), None));
    assert_links(&list, &[2, 3, 1]);
}

/// Should move the first item between two others.
#[test]
fn lexical_list_move_first_to_middle() {
    let mut list = create(&[1, 2, 3]);
    list.move_to(&1, Some(&2), Some(&3)).unwrap();
    assert_links(&list, &[2, 1, 3]);
}

/// Should move the last item between two others.
#[test]
fn lexical_list_move_last_to_middle() {
    let mut list = create(&[1, 2, 3]);
    list.move_to(&3, Some(&1), Some(&2)).unwrap();
    assert_links(&list, &[1, 3, 2]);
}

/// Should move a middle item to both ends.
#[test]
fn lexical_list_move_middle_to_ends() {
    let mut list = create(&[1, 2, 3, 4]);
    list.move_to(&2, None, Some(&1)).unwrap();
    assert_links(&list, &[2, 1, 3, 4]);
    list.move_to(&3, Some(&4), None).unwrap();
    assert_links(&list, &[2, 1, 4, 3]);
}

/// Should swap two items in a list of two.
#[test]
fn lexical_list_move_swap_pair() {
    let mut list = create(&[1, 2]);
    list.move_to(&2, None, Some(&1)).unwrap();
    assert_links(&list, &[2, 1]);
    list.move_to(&2, Some(&1), None).unwrap();
    assert_links(&list, &[1, 2]);
}

/// Should keep the list consistent after many consecutive moves.
#[test]
fn lexical_list_move_many() {
    let mut list = create(&[1, 2, 3, 4, 5]);
    let mut expected = vec![1, 2, 3, 4, 5];
    let moves: [(u32, Option<u32>, Option<u32>); 6] = [
        (5, None, Some(1)),
        (1, Some(4), None),
        (3, Some(5), Some(2)),
        (2, None, Some(5)),
        (4, Some(5), Some(3)),
        (1, Some(2), Some(5)),
    ];
    for (id, previous, next) in moves {
        list.move_to(&id, previous.as_ref(), next.as_ref()).unwrap();
        expected.retain(|other| *other != id);
        let index = previous.map_or(0, |previous| {
            expected
                .iter()
                .position(|other| *other == previous)
                .unwrap()
                + 1
        });
        expected.insert(index, id);
        assert_links(&list, &expected);
    }
}

/// Should insert repeatedly at the same gap without breaking the order.
#[test]
fn lexical_list_move_same_gap() {
    let ids: Vec<u32> = (1..=12).collect();
    let mut list = create(&ids);
    let mut expected = ids.clone();
    for _ in 0..10 {
        let last = *list.last().unwrap().id();
        let (first, second) = (expected[0], expected[1]);
        list.move_to(&last, Some(&first), Some(&second)).unwrap();
        expected.retain(|other| *other != last);
        expected.insert(1, last);
        assert_links(&list, &expected);
    }
}

/// Should keep the selection pointing to the moved item.
#[test]
fn lexical_list_move_keeps_selection() {
    let mut list = create(&[1, 2, 3]);
    list.select(&1);
    list.move_to(&1, Some(&3), None).unwrap();
    assert_eq!(list.selected().map(|item| *item.id()), Some(1));
    assert_eq!(
        list.selected().map(|item| *item.id()),
        list.last().map(|item| *item.id())
    );
}
