// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a value as a vertical bar that goes up from zero, or down if it is negative, a box on each line it fills.

use crate::drawn::{DotArea, Primitive, Role, DOTS_ACROSS, DOTS_DOWN};

/// Whether a gauge's bar fills a line of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GaugeFill {
    Empty,
    Full,
}

/// The columns a bar is across, in the middle of its cell.
const BAR_COLUMNS: usize = 3;

/// Whether a value's bar fills the line standing for a level.
pub fn gauge_fill(value: i64, level: i64) -> GaugeFill {
    if (level > 0 && value >= level) || (level < 0 && value <= level) {
        GaugeFill::Full
    } else {
        GaugeFill::Empty
    }
}

/// The box a bar fills on a line of a drawing, across the middle of a cell from a column for a width; none where it
/// fills nothing.
pub fn bar_box(fill: GaugeFill, line: u32, (column, width): (usize, usize)) -> Option<Primitive> {
    if fill == GaugeFill::Empty {
        return None;
    }
    let left = (column + width.saturating_sub(BAR_COLUMNS) / 2) as u32 * DOTS_ACROSS;
    let width = BAR_COLUMNS.min(width) as u32 * DOTS_ACROSS;
    let area = DotArea { left, top: line * DOTS_DOWN, width, height: DOTS_DOWN };
    Some(Primitive::Box { area, role: Role::Gauge })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gauge_below_zero_fills_downward() {
        let value = -2;
        let reached = -2;
        let beyond = -3;
        let above = 1;
        assert_eq!(gauge_fill(value, reached), GaugeFill::Full);
        assert_eq!(gauge_fill(value, beyond), GaugeFill::Empty);
        assert_eq!(gauge_fill(value, above), GaugeFill::Empty);
    }

    #[test]
    fn a_bar_is_in_the_middle_of_its_cell() {
        let (line, column, cell) = (2, 10, 5);
        let middle = (column + 1) as u32 * DOTS_ACROSS;
        let bar = |fill| match bar_box(fill, line, (column, cell)) {
            Some(Primitive::Box { area, role: Role::Gauge }) => Some(area),
            _ => None,
        };
        let full = bar(GaugeFill::Full).expect("a full line's box");
        assert_eq!((full.left, full.top, full.height), (middle, line * DOTS_DOWN, DOTS_DOWN));
        assert_eq!(full.width, BAR_COLUMNS as u32 * DOTS_ACROSS);
        assert_eq!(bar(GaugeFill::Empty), None);
    }
}
