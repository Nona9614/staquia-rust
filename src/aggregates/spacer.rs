//! Spacing many positions at once (JavaScript `aggregates/spacer`): the room check of `sort_by` and `rebalance`,
//! and the spread of `repair`.

use crate::Position;
use crate::algorithms;
use crate::composer;
use crate::errors::{Direction, PositionError};
use crate::forger;
use crate::lexicon;
use crate::structs::NumberSystem;

/// Verifies that `count` positions can be stacked from `start` with `next`, without creating them: the last one
/// is `start + (count - 1)` in `N`, one addition of `ln` digits.
///
/// # Errors
///
/// The [`PositionError::EdgeReached`] the last `next` would return when there is no room.
pub(crate) fn stack_room(system: &NumberSystem, count: usize) -> Result<(), PositionError> {
    let base = system.base as u64;
    let middle = u64::from(lexicon::code(system, lexicon::middle(system)).unwrap_or(0));
    let mut remaining = count.saturating_sub(1) as u64;
    let mut carry = 0;
    for _ in 0..system.ln() {
        let digit = middle + remaining % base + carry;
        carry = digit / base;
        remaining /= base;
    }
    if carry == 0 && remaining == 0 {
        return Ok(());
    }
    // `next` stops at the last value of `N`: every digit is `last`
    let last = (base - 1) as u16;
    let edge = Position::new(
        system.signature,
        core::iter::repeat_n(last, system.ln()),
        core::iter::once(0),
    )
    .measured_as(system.ln());
    Err(PositionError::EdgeReached {
        position: edge,
        direction: Direction::Next,
    })
}

/// Gives `count` positions spread evenly between `left` and `right`, as short as possible but never longer
/// than `ln + 2` digits (nor reaching the threshold). Returns `None` if they don't fit in that length.
///
/// Each length `width` is tried from `ln + 1`: `left` is read rounded down and `right` rounded up (the composer's
/// `floor` and `ceil`), and the gap between them is divided in `count + 1` equal steps. The zeroes at the end of `Z`
/// are removed, keeping one digit. The JavaScript `spread` does the same, so both languages create the same
/// positions.
pub(crate) fn spread(
    system: &NumberSystem,
    left: &Position,
    right: &Position,
    count: usize,
) -> Option<Vec<Position>> {
    let ln = system.ln();
    let limit = (ln + 2)
        .min(system.lthreshold.saturating_sub(1))
        .min(system.lmax);
    for width in ln + 1..=limit {
        let low = composer::floor(left, width);
        let high = composer::ceil(system.base, right, width);
        let (gap, _) = algorithms::substract(system.base, &high, &low);
        let step = algorithms::divide(system.base, &gap, count as u64 + 1);
        if step.is_zero() {
            continue;
        }
        let mut current = low;
        let mut positions = Vec::with_capacity(count);
        for _ in 0..count {
            current = algorithms::add(system.base, &current, &step);
            let mut number = current.duplicate();
            // The zeroes at the end of `Z`, keeping one digit
            while number.upper > ln as i32 && number.get(0) == 0 {
                number.shrink(1);
            }
            positions.push(forger::compose(system, &number).ok()?);
        }
        return Some(positions);
    }
    None
}

#[cfg(test)]
mod tests {
    use crate::Staquia;

    /// Should agree with stacking the positions one by one: `stack_room(count)` fails exactly when the
    /// `count - 1` calls to `next` from `start` fail, with the same error.
    #[test]
    fn stack_room_agrees_with_next() {
        for (first, last, ln) in [
            ('a', 'a', 1),
            ('a', 'c', 1),
            ('a', 'c', 2),
            ('a', 'd', 2),
            ('a', 'z', 2),
            ('a', 'b', 3),
        ] {
            let system = Staquia::create('!', first, last, ln, 3, 0.0).expect("valid system");
            let mut room: usize = 0; // the positions that fit, stacked one by one
            let mut position = system.start().expect("start");
            let edge = loop {
                room += 1;
                match system.next(&position) {
                    Ok(next) => position = next,
                    Err(error) => break error,
                }
            };
            for count in [
                0,
                1,
                room.saturating_sub(1),
                room,
                room + 1,
                room + 10,
                usize::MAX,
            ] {
                let expected = if count <= room { Ok(()) } else { Err(edge) };
                assert_eq!(
                    super::stack_room(system.system(), count),
                    expected,
                    "{count} positions in a system from {first} to {last} with ln {ln} (room {room})"
                );
            }
        }
    }
}
