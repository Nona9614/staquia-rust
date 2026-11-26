//! Giving positions to many entries at once.

use crate::algorithms::vectors::{add, divide, substract};
use crate::{Position, PositionError, Staquia};

/// Gives a position to each run of entries without one: between two positions the gap is bisected, at the
/// start and at the end the positions are stacked. Returns `false` if there is no room.
pub(super) fn fill(system: &Staquia, positions: &mut [Option<Position>]) -> bool {
    fn bisect(
        system: &Staquia,
        positions: &mut [Option<Position>],
        from: usize,
        to: usize,
        left: &Position,
        right: &Position,
    ) -> bool {
        if from >= to {
            return true;
        }
        let middle = (from + to) >> 1;
        let Ok(core) = system.exact_core(left, right) else {
            return false;
        };
        positions[middle] = Some(core);
        bisect(system, positions, from, middle, left, &core)
            && bisect(system, positions, middle + 1, to, &core, right)
    }

    let mut i = 0;
    while i < positions.len() {
        if positions[i].is_some() {
            i += 1;
            continue;
        }
        // The run of entries without position is [i, j)
        let mut j = i;
        while j < positions.len() && positions[j].is_none() {
            j += 1;
        }
        let left = i.checked_sub(1).and_then(|k| positions[k]);
        let right = positions.get(j).copied().flatten();
        match (left, right) {
            (Some(left), Some(right)) => {
                if !bisect(system, positions, i, j, &left, &right) {
                    return false;
                }
            }
            (None, Some(right)) => {
                let mut reference = right;
                for k in (i..j).rev() {
                    let Ok(previous) = system.exact_previous(&reference) else {
                        return false;
                    };
                    positions[k] = Some(previous);
                    reference = previous;
                }
            }
            (left, None) => {
                let mut reference = match left {
                    Some(left) => system.exact_next(&left),
                    None => system.exact_start(),
                };
                let run = &mut positions[i..j];
                let count = run.len();
                for (k, slot) in run.iter_mut().enumerate() {
                    let Ok(position) = reference else {
                        return false;
                    };
                    *slot = Some(position);
                    if k + 1 < count {
                        reference = system.exact_next(&position);
                    }
                }
            }
        }
        i = j;
    }
    true
}

/// Gives every entry a new position, stacked from the start position.
pub(super) fn respace(
    system: &Staquia,
    positions: &mut [Option<Position>],
) -> Result<(), PositionError> {
    let mut reference = system.exact_start();
    let count = positions.len();
    for (i, slot) in positions.iter_mut().enumerate() {
        let position = reference?;
        *slot = Some(position);
        if i + 1 < count {
            reference = system.exact_next(&position);
        }
    }
    Ok(())
}

/// Gives `count` positions spread evenly between `left` and `right`, as short as possible but never longer
/// than `ln + 2` digits (nor reaching the threshold). Returns `None` if they don't fit in that length.
///
/// Each length `width` is tried from `ln + 1`: both walls are read as integers of `width` digits (`left`
/// truncated, `right` rounded up), and the gap between them is divided in `count + 1` equal steps. The zeroes
/// at the end of `Z` are removed, keeping one digit. The JavaScript `spread` does the same, digit by digit,
/// so both languages create the same positions.
pub(super) fn spread(
    system: &Staquia,
    left: &Position,
    right: &Position,
    count: usize,
) -> Option<Vec<Position>> {
    let ln = system.ln();
    let base = u64::from(system.base());
    let limit = (ln + 2)
        .min(system.threshold_length().saturating_sub(1))
        .min(system.max_length());
    let (left, right) = (left.digits(), right.digits());
    let divisor = count as u64 + 1;
    for width in ln + 1..=limit {
        // `width + 1` digits, the most significant first: the first one only holds a carry
        let read = |digits: &[u16]| -> Vec<u64> {
            core::iter::once(0)
                .chain((0..width).map(|i| digits.get(i).map_or(0, |d| u64::from(*d))))
                .collect()
        };
        let low = read(left);
        let mut high = read(right);
        if right.iter().skip(width).any(|digit| *digit != 0) {
            add(&mut high, &[1], base);
        }
        let gap = substract(&high, &low, base);
        let step = divide(&gap, divisor, base);
        if step.iter().all(|digit| *digit == 0) {
            continue;
        }
        let mut current = low;
        let mut positions = Vec::with_capacity(count);
        for _ in 0..count {
            add(&mut current, &step, base);
            let mut digits: Vec<u16> = current[1..].iter().map(|d| *d as u16).collect();
            while digits.len() > ln + 1 && digits.last() == Some(&0) {
                digits.pop();
            }
            positions.push(system.from_digits(&digits).ok()?);
        }
        return Some(positions);
    }
    None
}
