//! Positions between two others.

use super::*;

/// Should generate a position strictly between two adjacent positions.
#[test]
fn staquia_core_between_adjacent() {
    let system = system();
    let start = system.start().unwrap();
    let next = system.next(&start).unwrap();
    let core = system.core(&start, &next).unwrap();
    assert_before(&start, &core);
    assert_before(&core, &next);
}

/// Should keep the order while narrowing a gap from the right until the threshold.
#[test]
fn staquia_core_narrow_from_right() {
    narrow_until_threshold(false);
}

/// Should keep the order while narrowing a gap from the left until the threshold.
#[test]
fn staquia_core_narrow_from_left() {
    narrow_until_threshold(true);
}

/// Should return the error of a failed result passed as an argument. Rust passes positions, not results:
/// chaining with `and_then` (or `?`) gives back the same error.
#[test]
fn staquia_core_failed_argument() {
    let system = system();
    let start = system.start().unwrap();
    let failed = system.next(&forge("zzzz"));
    let error = failed.unwrap_err();
    let as_next = failed.and_then(|next| system.core(&start, &next));
    assert_eq!(
        as_next,
        Err(error),
        "A failed next argument must fail the core."
    );
    let as_previous = failed.and_then(|previous| system.core(&previous, &start));
    assert_eq!(
        as_previous,
        Err(error),
        "A failed previous argument must fail the core."
    );
}

/// Should generate the same position regardless of the arguments order.
#[test]
fn staquia_core_argument_order() {
    let system = system();
    let start = system.start().unwrap();
    let next = system.next(&system.next(&start).unwrap()).unwrap();
    assert_eq!(
        system.core(&start, &next).unwrap().to_string(),
        system.core(&next, &start).unwrap().to_string()
    );
}
