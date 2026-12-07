//! Moving a keyboard selection over a page of slots
//! (`IngredientGridLayout.findNextSlot`).

/// The next filled slot from `current` going `step` slots at a time in rows
/// of `columns`; within its row unless `cross`. When a column ends, the
/// nearest filled one of the next row in that direction. `current` may lie
/// just outside the page, for entering it from a page turn.
#[must_use]
pub fn next_slot(
    filled: &[bool],
    columns: isize,
    current: isize,
    step: isize,
    cross: bool,
) -> Option<usize> {
    let len = isize::try_from(filled.len()).unwrap_or(isize::MAX);
    let columns = columns.max(1);
    let at = |i: isize| -> Option<usize> {
        let i = usize::try_from(i).ok()?;
        filled.get(i).copied().unwrap_or(false).then_some(i)
    };
    let mut next = current + step;
    while (0..len).contains(&next) {
        if !cross && next / columns != current / columns {
            return None;
        }
        if let Some(found) = at(next) {
            return Some(found);
        }
        next += step;
    }
    if step.abs() <= 1 {
        return None;
    }
    let column = current.rem_euclid(columns);
    let mut row = (current.div_euclid(columns) + step.signum()) * columns;
    while (0..len).contains(&row) {
        for offset in 1..columns {
            let (left, right) = (row + column - offset, row + column + offset);
            if left >= row
                && let Some(found) = at(left)
            {
                return Some(found);
            }
            if right < row + columns
                && let Some(found) = at(right)
            {
                return Some(found);
            }
        }
        row += step;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_like_jei_over_a_page() {
        // Three columns, seven filled of nine.
        let filled = [true, true, true, true, true, true, true, false, false];
        assert_eq!(next_slot(&filled, 3, 0, 1, false), Some(1));
        assert_eq!(next_slot(&filled, 3, 2, 1, false), None, "the row ends");
        assert_eq!(next_slot(&filled, 3, 2, 1, true), Some(3), "Tab goes on");
        assert_eq!(
            next_slot(&filled, 3, 1, 3, true),
            Some(4),
            "down keeps the column"
        );
        assert_eq!(
            next_slot(&filled, 3, 5, 3, true),
            Some(6),
            "nearest in the last row"
        );
        assert_eq!(next_slot(&filled, 3, 6, 3, true), None);
        assert_eq!(
            next_slot(&filled, 3, -3 + 1, 3, true),
            Some(1),
            "entering from above"
        );
        assert_eq!(
            next_slot(&filled, 3, 9 + 2, -3, true),
            Some(5),
            "entering from below"
        );
        assert_eq!(
            next_slot(&filled, 3, 9, -1, true),
            Some(6),
            "the last filled one"
        );
    }
}
