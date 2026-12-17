// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a value as a vertical bar that goes up from zero, or down if it is negative, a box on each line it fills.

use crate::drawn::{DotArea, Primitive, Role, DOTS_ACROSS, DOTS_DOWN};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolution {
    Whole,
    Halves,
}

/// How much of a line of a gauge its bar fills: none, the lower half, or all of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GaugeFill {
    Empty,
    Half,
    Full,
}

const LEVELS_PER_LINE: i64 = 2;
/// The columns a bar is across, in the middle of its cell.
const BAR_COLUMNS: usize = 3;

/// How much of the line standing for a level a value's bar fills.
pub fn gauge_fill(value: i64, line: i64, resolution: Resolution) -> GaugeFill {
    let (upper, lower) = match resolution {
        Resolution::Whole => (line, line),
        Resolution::Halves => {
            (LEVELS_PER_LINE * line + LEVELS_PER_LINE, LEVELS_PER_LINE * line + 1)
        }
    };
    let reaches = |level: i64| (level > 0 && value >= level) || (level < 0 && value <= level);
    if reaches(upper) {
        GaugeFill::Full
    } else if reaches(lower) {
        GaugeFill::Half
    } else {
        GaugeFill::Empty
    }
}

/// The box a bar fills on a line of a drawing, across the middle of a cell from a column for a width; none where it
/// fills nothing.
pub fn bar_box(fill: GaugeFill, line: u32, (column, width): (usize, usize)) -> Option<Primitive> {
    let left = (column + width.saturating_sub(BAR_COLUMNS) / 2) as u32 * DOTS_ACROSS;
    let (top, height) = match fill {
        GaugeFill::Empty => return None,
        GaugeFill::Half => (line * DOTS_DOWN + DOTS_DOWN / 2, DOTS_DOWN / 2),
        GaugeFill::Full => (line * DOTS_DOWN, DOTS_DOWN),
    };
    let width = BAR_COLUMNS.min(width) as u32 * DOTS_ACROSS;
    Some(Primitive::Box { area: DotArea { left, top, width, height }, role: Role::Gauge })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerticalGauge {
    pub value: i64,
    pub lines: Vec<i64>,
    pub resolution: Resolution,
}

impl VerticalGauge {
    pub fn from_rows(value: i64, rows: usize) -> VerticalGauge {
        VerticalGauge {
            value,
            lines: (1..=rows as i64).rev().collect(),
            resolution: Resolution::Whole,
        }
    }

    /// How much of each of its lines the bar fills, from the top.
    pub fn fills(&self) -> Vec<GaugeFill> {
        self.lines.iter().map(|line| gauge_fill(self.value, *line, self.resolution)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rising_gauge_fills_from_the_bottom_up_to_its_value() {
        let rows = 7;
        let degree = 3;
        let fills = VerticalGauge::from_rows(degree, rows).fills();
        let full: Vec<bool> = fills.iter().map(|fill| *fill == GaugeFill::Full).collect();
        let empty_above = rows - degree as usize;
        assert_eq!(fills.len(), rows);
        assert!(full[..empty_above].iter().all(|on| !on));
        assert!(full[empty_above..].iter().all(|on| *on));
    }

    #[test]
    fn a_gauge_below_zero_fills_downward() {
        let value = -2;
        let reached = -2;
        let beyond = -3;
        let above = 1;
        assert_eq!(gauge_fill(value, reached, Resolution::Whole), GaugeFill::Full);
        assert_eq!(gauge_fill(value, beyond, Resolution::Whole), GaugeFill::Empty);
        assert_eq!(gauge_fill(value, above, Resolution::Whole), GaugeFill::Empty);
    }

    #[test]
    fn a_line_of_halves_is_half_full_at_its_lower_level() {
        let line = 1;
        let lower = 3;
        let upper = 4;
        assert_eq!(gauge_fill(lower, line, Resolution::Halves), GaugeFill::Half);
        assert_eq!(gauge_fill(upper, line, Resolution::Halves), GaugeFill::Full);
        assert_eq!(gauge_fill(lower - 1, line, Resolution::Halves), GaugeFill::Empty);
    }

    #[test]
    fn a_bar_stands_in_the_middle_of_its_cell_and_a_half_fills_the_lines_lower_half() {
        let (line, column, cell) = (2, 10, 5);
        let middle = (column + 1) as u32 * DOTS_ACROSS;
        let bar = |fill| match bar_box(fill, line, (column, cell)) {
            Some(Primitive::Box { area, role: Role::Gauge }) => Some(area),
            _ => None,
        };
        let full = bar(GaugeFill::Full).expect("a full line's box");
        assert_eq!((full.left, full.top, full.height), (middle, line * DOTS_DOWN, DOTS_DOWN));
        assert_eq!(full.width, BAR_COLUMNS as u32 * DOTS_ACROSS);
        let half = bar(GaugeFill::Half).expect("a half line's box");
        assert_eq!((half.top, half.height), (line * DOTS_DOWN + DOTS_DOWN / 2, DOTS_DOWN / 2));
        assert_eq!(bar(GaugeFill::Empty), None);
    }
}
