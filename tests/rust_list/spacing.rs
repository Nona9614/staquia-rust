//! Exhausted gaps, set, set_untrusted and the rest of the spacing.

use super::*;

#[test]
fn an_exhausted_gap_fails_without_changes_and_recovers_after_rebalance() {
    let mut list = list(&[1, 2, 3]);
    // Moves the last item right after the first one, again and again: the same gap narrows
    let error = loop {
        let ids = order(&list);
        if let Err(error) = list.move_to(&ids[2], Some(&ids[0]), Some(&ids[1])) {
            break error;
        }
        assert_consistent(&list);
    };
    assert!(
        matches!(
            error,
            LexicalError::Position(PositionError::ThresholdReached { .. })
        ),
        "{error}"
    );
    let snapshot: Vec<(u32, String)> = list
        .iter()
        .map(|item| (item.value().id, item.value().position.clone()))
        .collect();
    let ids = order(&list);
    assert!(list.move_to(&ids[2], Some(&ids[0]), Some(&ids[1])).is_err());
    let unchanged: Vec<(u32, String)> = list
        .iter()
        .map(|item| (item.value().id, item.value().position.clone()))
        .collect();
    assert_eq!(snapshot, unchanged);
    // Rebalancing spaces the positions again, keeping the order
    let affected: Vec<u32> = list
        .rebalance()
        .unwrap()
        .iter()
        .map(|item| item.value().id)
        .collect();
    assert!(!affected.is_empty());
    assert_eq!(
        order(&list),
        snapshot.iter().map(|(id, _)| *id).collect::<Vec<_>>()
    );
    assert_eq!(list.first().unwrap().value().position, "mmmmm!");
    list.move_to(&ids[2], Some(&ids[0]), Some(&ids[1])).unwrap();
    assert_consistent(&list);
}

#[test]
fn set_trusts_ordered_rows_and_rejects_broken_ones_without_changes() {
    let mut list = list(&[7]);
    let affected = list
        .set(vec![
            stored(1, "mmmmm!"),
            stored(2, "mmmmn!"),
            stored(3, "n"),
        ])
        .unwrap();
    assert!(affected.is_empty());
    assert_eq!(order(&list), [1, 2, 3]);
    for (rows, error) in [
        (
            vec![stored(4, "b"), stored(5, "a")],
            LexicalError::NotOrdered {
                index: 1,
                previous: 4,
                previous_position: "b".into(),
                id: 5,
                position: "a".into(),
            },
        ),
        (
            vec![stored(4, "a"), stored(5, "a")],
            LexicalError::NotOrdered {
                index: 1,
                previous: 4,
                previous_position: "a".into(),
                id: 5,
                position: "a".into(),
            },
        ),
        (
            vec![stored(4, "a"), stored(4, "b")],
            LexicalError::DuplicateId(4),
        ),
        (
            vec![stored(4, "")],
            LexicalError::InvalidPosition {
                id: 4,
                reason: None,
            },
        ),
        (
            vec![stored(4, "A")],
            LexicalError::InvalidPosition {
                id: 4,
                reason: Some(PositionError::InvalidCharacter {
                    character: 'A',
                    index: 0,
                }),
            },
        ),
    ] {
        let rejected = list.set(rows.clone()).unwrap_err();
        assert_eq!(rejected.error, error);
        // The rows come back untouched
        assert_eq!(rejected.value, rows);
        assert_eq!(order(&list), [1, 2, 3]);
    }
}

#[test]
fn set_untrusted_repairs_and_reports_the_affected_rows() {
    let mut list: LexicalList<Task> = LexicalList::new(system());
    let rows = vec![
        stored(1, "c"),
        stored(2, "a"),
        stored(3, "a"),
        stored(4, ""),
        stored(5, "b"),
        stored(6, "A"),
    ];
    let mut affected: Vec<u32> = list
        .set_untrusted(rows)
        .unwrap()
        .iter()
        .map(|item| item.value().id)
        .collect();
    affected.sort_unstable();
    // 2 keeps "a", 3 is repaired after it, 4 and 6 are added at the end
    assert_eq!(order(&list), [2, 3, 5, 1, 4, 6]);
    assert_eq!(affected, [3, 4, 6]);
    assert_eq!(list.find(&2).unwrap().value().position, "a!!!!!");
    assert_consistent(&list);
    // Sorted rows are not affected
    let rows: Vec<Task> = list.iter().map(|item| item.value().clone()).collect();
    assert!(list.set_untrusted(rows).unwrap().is_empty());
    // An empty array empties the list
    assert!(list.set(Vec::new()).unwrap().is_empty());
    assert!(list.is_empty());
}

#[test]
fn sort_by_fails_without_changes_when_there_is_no_room() {
    // N of one digit from the middle "b" of "a".."c": only "b" and "c" can be stacked
    let system = Staquia::create('!', 'a', 'c', 1, 4, 0.0).unwrap();
    let mut list = LexicalList::new(system);
    list.push(task(1)).unwrap();
    list.unshift(task(2)).unwrap();
    list.unshift(task(3)).unwrap();
    let before: Vec<(u32, String)> = list
        .iter()
        .map(|item| (item.value().id, item.value().position.clone()))
        .collect();
    assert!(list.rebalance().is_err());
    let after: Vec<(u32, String)> = list
        .iter()
        .map(|item| (item.value().id, item.value().position.clone()))
        .collect();
    assert_eq!(before, after);
    assert_consistent(&list);
}
