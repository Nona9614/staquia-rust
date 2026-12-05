//! Loading rows with set and set_untrusted.

use super::*;

/// Should build the list from an array of items.
#[test]
fn lexical_list_set() {
    let mut list = new();
    list.set(vec![
        stored(1, "aaaa"),
        stored(2, "bbbb"),
        stored(3, "cccc"),
    ])
    .unwrap();
    assert_links(&list, &[1, 2, 3]);
    assert_eq!(list.find(&2).unwrap().position().to_string(), "bbbb!");
}

/// Should return no affected items and the list itself on trusted input.
#[test]
fn lexical_list_set_trusted_result() {
    let mut list = new();
    let affected = list
        .set(vec![stored(1, "aaaa"), stored(2, "bbbb")])
        .unwrap();
    assert!(affected.is_empty());
    assert_eq!(list.len(), 2);
}

/// Should reject positions out of order keeping the current content.
#[test]
fn lexical_list_set_trusted_not_ordered() {
    let mut list = create(&[1, 2]);
    let values = vec![stored(7, "aaaa"), stored(8, "cccc"), stored(9, "bbbb")];
    let rejected = list.set(values.clone()).unwrap_err();
    assert_eq!(kind(&rejected.error), "not-ordered");
    let message = rejected.error.to_string();
    assert!(
        message.contains(r#"(index 2: id 9 "bbbb" is not after id 8 "cccc")"#),
        "{message}"
    );
    assert!(message.contains(r#"COLLATE "C""#), "{message}");
    assert_links(&list, &[1, 2]);
    assert_eq!(rejected.value, values, "The values must not be modified.");
}

/// Should reject equal positions when trusted.
#[test]
fn lexical_list_set_trusted_equal() {
    let mut list = create(&[1]);
    assert_lexical_error(
        list.set(vec![stored(7, "bbbb"), stored(8, "bbbb!!")]),
        "not-ordered",
    );
    assert_links(&list, &[1]);
}

/// Should reject empty or invalid positions when trusted keeping the current content.
#[test]
fn lexical_list_set_trusted_invalid_position() {
    let mut list = create(&[1]);
    let values = vec![stored(7, "aaaa"), stored(8, "")];
    let rejected = list.set(values.clone()).unwrap_err();
    assert_eq!(kind(&rejected.error), "position");
    assert_lexical_error(
        list.set(vec![stored(7, "aaaa"), stored(8, "bbbbzzzzzzzzzz")]),
        "position",
    );
    assert_links(&list, &[1]);
    assert_eq!(
        rejected.value[0].position, "aaaa",
        "The values must not be modified."
    );
}

/// Should reject positions with characters of another system when trusted.
#[test]
fn lexical_list_set_trusted_foreign_characters() {
    let mut list = create(&[1]);
    assert_lexical_error(
        list.set(vec![stored(7, "aaaa"), stored(8, "¼¼¼¼¿!")]),
        "position",
    );
    assert_links(&list, &[1]);
}

/// Should repair positions with characters of another system when untrusted.
#[test]
fn lexical_list_set_untrusted_foreign_characters() {
    let mut list = new();
    let affected = ids(&list
        .set_untrusted(vec![
            stored(1, "¼¼¼¼¼!"),
            stored(2, "bbbb"),
            stored(3, "aaAa"),
        ])
        .unwrap());
    assert_eq!(affected, [1, 3]);
    assert_links(&list, &[2, 1, 3]);
}

/// Should not affect any item on sorted untrusted input.
#[test]
fn lexical_list_set_untrusted_sorted() {
    let mut list = new();
    let affected = ids(&list
        .set_untrusted(vec![stored(1, "aaaa"), stored(2, "bbbb")])
        .unwrap());
    assert!(affected.is_empty());
    assert_links(&list, &[1, 2]);
}

/// Should sort untrusted input by position without changing any position.
#[test]
fn lexical_list_set_untrusted_out_of_order() {
    let mut list = new();
    let rows = vec![
        stored(1, "cccc"),
        stored(2, "aaaa"),
        stored(3, "dddd"),
        stored(4, "bbbb"),
    ];
    let affected = ids(&list.set_untrusted(rows).unwrap());
    assert!(affected.is_empty());
    assert_links(&list, &[2, 4, 1, 3]);
}

/// Should keep the first equal position and repair the others right after it.
#[test]
fn lexical_list_set_untrusted_equal() {
    let mut list = new();
    let rows = vec![
        stored(1, "aaaa"),
        stored(2, "bbbb"),
        stored(3, "bbbb"),
        stored(4, "bbbb!!"),
        stored(5, "cccc"),
    ];
    let affected = list.set_untrusted(rows).unwrap();
    assert_eq!(ids(&affected), [3, 4]);
    for item in &affected {
        assert_eq!(item.value().position, item.position().to_string());
    }
    assert_links(&list, &[1, 2, 3, 4, 5]);
}

/// Should append empty and invalid positions at the end in the incoming order.
#[test]
fn lexical_list_set_untrusted_missing_positions() {
    let mut list = new();
    let rows = vec![
        stored(1, ""),
        stored(2, "bbbb"),
        stored(3, "bbbbzzzzzzzzzz"),
        stored(4, "aaaa"),
    ];
    let affected = ids(&list.set_untrusted(rows).unwrap());
    assert_eq!(affected, [1, 3]);
    assert_links(&list, &[4, 2, 1, 3]);
}

/// Should give positions from the start when none is valid.
#[test]
fn lexical_list_set_untrusted_no_positions() {
    let mut list = new();
    let affected = ids(&list
        .set_untrusted(vec![stored(1, ""), stored(2, ""), stored(3, "")])
        .unwrap());
    assert_eq!(affected, [1, 2, 3]);
    assert_links(&list, &[1, 2, 3]);
    assert_eq!(list.first().unwrap().position().to_string(), position(0));
}

/// Should repair many equal positions keeping them short.
#[test]
fn lexical_list_set_untrusted_many_equal() {
    let mut rows: Vec<Value> = (0..=30).map(|id| stored(id, "bbbb")).collect();
    rows.push(stored(31, "bbbc"));
    let expected: Vec<u32> = rows.iter().map(|row| row.id).collect();
    let mut list = new();
    assert_eq!(list.set_untrusted(rows).unwrap().len(), 30);
    assert_links(&list, &expected);
}

/// Should space every position again when there is no room to repair.
#[test]
fn lexical_list_set_untrusted_respace() {
    let mut list = new();
    let affected = ids(&list
        .set_untrusted(vec![stored(1, "zzzz"), stored(2, "zzzz")])
        .unwrap());
    assert_links(&list, &[1, 2]);
    assert_eq!(list.first().unwrap().position().to_string(), position(0));
    assert_eq!(affected, [1, 2]);
}

/// Should still reject invalid or duplicated ids when untrusted. Rust ids can't be null, so only the
/// duplicated ids are checked.
#[test]
fn lexical_list_set_untrusted_invalid_ids() {
    let mut list = create(&[1]);
    assert_lexical_error(
        list.set_untrusted(vec![stored(7, "aaaa"), stored(7, "bbbb")]),
        "duplicate-id",
    );
    assert_links(&list, &[1]);
}

/// Should replace the previous content when setting a new array.
#[test]
fn lexical_list_set_replaces() {
    let mut list = create(&[1, 2, 3]);
    list.set(vec![stored(7, "aaaa"), stored(8, "bbbb")])
        .unwrap();
    assert_links(&list, &[7, 8]);
    assert!(list.find(&1).is_none());
}

/// Should empty the list when setting an empty array.
#[test]
fn lexical_list_set_empty() {
    let mut list = create(&[1, 2, 3]);
    list.set(Vec::new()).unwrap();
    assert_links(&list, &[]);
}

/// Should reject an array with a null or undefined id keeping the current content. Rust ids can't be null:
/// the closest is a row that can't be trusted, which also keeps the content.
#[test]
fn lexical_list_set_invalid_id() {
    let mut list = create(&[1, 2]);
    assert_lexical_error(list.set(vec![stored(7, "aaaa"), stored(8, "")]), "position");
    assert_links(&list, &[1, 2]);
}

/// Should allow push, delete and move after setting an array.
#[test]
fn lexical_list_set_then_mutate() {
    let mut list = new();
    list.set(vec![stored(1, "aaaa"), stored(2, "bbbb")])
        .unwrap();
    list.push(value(3)).unwrap();
    assert_links(&list, &[1, 2, 3]);
    list.move_to(&3, None, Some(&1)).unwrap();
    assert_links(&list, &[3, 1, 2]);
    list.delete(&1).unwrap();
    assert_links(&list, &[3, 2]);
}

/// Should clear every item from the list.
#[test]
fn lexical_list_clear() {
    let mut list = create(&[1, 2, 3]);
    list.clear();
    assert_links(&list, &[]);
    list.push(value(4)).unwrap();
    assert_links(&list, &[4]);
}
