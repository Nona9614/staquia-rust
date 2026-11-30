//! The values of a list: written positions, rejected values given back, lookups and selection.

use super::*;

#[test]
fn push_and_unshift_write_the_positions_into_the_values() {
    let mut list = list(&[1, 2]);
    list.unshift(task(0)).unwrap();
    let pushed = list.push(stored(3, "ignored")).unwrap();
    assert_eq!(pushed.value().position, "mmmmo!");
    let positions: Vec<&str> = list
        .iter()
        .map(|item| item.value().position.as_str())
        .collect();
    assert_eq!(positions, ["mmmml!", "mmmmm!", "mmmmn!", "mmmmo!"]);
    assert_eq!(order(&list), [0, 1, 2, 3]);
    assert_consistent(&list);
}

#[test]
fn a_rejected_value_is_given_back() {
    let mut list = list(&[1]);
    let rejected = list
        .push(Task {
            id: 1,
            title: "again",
            position: String::new(),
        })
        .unwrap_err();
    assert_eq!(rejected.error, LexicalError::DuplicateId(1));
    assert_eq!(rejected.into_value().title, "again");
    let rejected = list.unshift(task(1)).unwrap_err();
    assert_eq!(rejected.error, LexicalError::DuplicateId(1));
    // Converts into the crate error with `?`
    let error: staquia::Error<u32> = list.push(task(1)).unwrap_err().into();
    assert_eq!(error, staquia::Error::Lexical(LexicalError::DuplicateId(1)));
}

#[test]
fn find_at_and_contains() {
    let list = list(&[10, 20, 30]);
    assert_eq!(list.find(&20).unwrap().value().id, 20);
    assert!(list.find(&40).is_none());
    assert!(list.contains(&30) && !list.contains(&0));
    assert_eq!(list.at(0).unwrap().id(), &10);
    assert_eq!(list.at(2).unwrap().id(), &30);
    assert!(list.at(3).is_none());
    assert_eq!((&list).into_iter().len(), 3);
}

#[test]
fn find_mut_changes_the_value_in_place() {
    let mut list = list(&[1]);
    list.find_mut(&1).unwrap().title = "renamed";
    assert_eq!(list.find(&1).unwrap().value().title, "renamed");
}

#[test]
fn selection_follows_the_item() {
    let mut list = list(&[1, 2, 3]);
    assert_eq!(list.select(&2).unwrap().id(), &2);
    list.move_to(&2, Some(&3), None).unwrap();
    assert_eq!(list.selected().unwrap().id(), &2);
    list.delete(&1).unwrap();
    assert_eq!(list.selected().unwrap().id(), &2);
    list.delete(&2).unwrap();
    assert!(list.selected().is_none());
    assert!(list.select(&7).is_none());
    list.select(&3);
    list.deselect();
    assert!(list.selected().is_none());
    list.select(&3);
    list.clear();
    assert!(list.selected().is_none() && list.is_empty());
}

#[test]
fn push_and_unshift_fail_at_the_edges_of_n_and_give_the_value_back() {
    // N of one digit, from the middle "b" of "a".."c"
    let system = Staquia::create('!', 'a', 'c', 1, 4, 0.0).unwrap();
    let mut list = LexicalList::new(system);
    list.push(task(1)).unwrap(); // "b!"
    list.push(task(2)).unwrap(); // "c!"
    let rejected = list.push(task(3)).unwrap_err();
    assert!(
        matches!(
            rejected.error,
            LexicalError::Position(PositionError::EdgeReached { .. })
        ),
        "{}",
        rejected.error
    );
    assert_eq!(rejected.value.id, 3);
    list.unshift(task(4)).unwrap(); // "a!"
    list.unshift(task(5)).unwrap(); // "!!", the zero
    assert!(list.unshift(task(6)).is_err());
    let positions: Vec<&str> = list
        .iter()
        .map(|item| item.value().position.as_str())
        .collect();
    assert_eq!(positions, ["!!", "a!", "b!", "c!"]);
    assert_consistent(&list);
}
