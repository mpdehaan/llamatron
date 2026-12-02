// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A vertical gauge: a value as a column of blocks, a line full where the value reaches its level, above zero upward
//! and below zero downward, each line a whole level or two halves of one.

use llamatron_strings::marks;

use crate::screen::text::Text;
use crate::widgets::controls::label::Label;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::Widget;

/// How much of the value a line of the gauge stands for: one level, or two, its lower half drawn as a half block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolution {
    Whole,
    Halves,
}

/// The levels a line of halves stands for: its lower one and its upper one.
const LEVELS_A_LINE: i64 = 2;

/// One line of a gauge: full where the value reaches the line's level (at or above a level over zero, at or below one
/// under it), half full where it reaches only a line of halves' lower level, else empty.
pub fn gauge_cell(value: i64, line: i64, resolution: Resolution) -> &'static str {
    let (upper, lower) = match resolution {
        Resolution::Whole => (line, line),
        Resolution::Halves => (
            LEVELS_A_LINE * line + LEVELS_A_LINE,
            LEVELS_A_LINE * line + 1,
        ),
    };
    let reaches = |level: i64| (level > 0 && value >= level) || (level < 0 && value <= level);
    if reaches(upper) {
        marks::MSG_GAUGE_BAR
    } else if reaches(lower) {
        marks::MSG_GAUGE_HALF_BAR
    } else {
        ""
    }
}

/// A column of a value's levels, top to bottom.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerticalGauge {
    pub value: i64,
    pub lines: Vec<i64>,
    pub resolution: Resolution,
}

impl VerticalGauge {
    /// A gauge of whole levels from a number of rows at the top down to 1.
    pub fn rising(value: i64, rows: usize) -> VerticalGauge {
        VerticalGauge {
            value,
            lines: (1..=rows as i64).rev().collect(),
            resolution: Resolution::Whole,
        }
    }

    /// Each line's cell, top to bottom.
    pub fn cells(&self) -> Vec<String> {
        self.lines
            .iter()
            .map(|line| gauge_cell(self.value, *line, self.resolution).to_string())
            .collect()
    }
}

impl Widget for VerticalGauge {
    fn measure(&self, _width: usize) -> Size {
        let lines = self.cells();
        let width = lines
            .iter()
            .map(|line| Label::value(line).measure(0).width)
            .max()
            .unwrap_or(0);
        Size {
            width,
            height: lines.len(),
        }
    }

    fn draw(&self, width: usize, map: &mut Map) -> Vec<Text> {
        self.cells()
            .iter()
            .flat_map(|line| Label::value(line).draw(width, map))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rising_gauge_fills_from_the_bottom_up_to_its_value() {
        let rows = 7;
        let degree = 3;
        let cells = VerticalGauge::rising(degree, rows).cells();
        let full: Vec<bool> = cells
            .iter()
            .map(|cell| cell == marks::MSG_GAUGE_BAR)
            .collect();
        let empty_above = rows - degree as usize;
        assert_eq!(cells.len(), rows);
        assert!(full[..empty_above].iter().all(|on| !on));
        assert!(full[empty_above..].iter().all(|on| *on));
    }

    #[test]
    fn a_gauge_below_zero_fills_downward() {
        let value = -2;
        let reached = -2;
        let beyond = -3;
        let above = 1;
        assert_eq!(
            gauge_cell(value, reached, Resolution::Whole),
            marks::MSG_GAUGE_BAR
        );
        assert_eq!(gauge_cell(value, beyond, Resolution::Whole), "");
        assert_eq!(gauge_cell(value, above, Resolution::Whole), "");
    }

    #[test]
    fn a_line_of_halves_is_half_full_at_its_lower_level() {
        let line = 1;
        let lower = 3;
        let upper = 4;
        assert_eq!(
            gauge_cell(lower, line, Resolution::Halves),
            marks::MSG_GAUGE_HALF_BAR
        );
        assert_eq!(
            gauge_cell(upper, line, Resolution::Halves),
            marks::MSG_GAUGE_BAR
        );
        assert_eq!(gauge_cell(lower - 1, line, Resolution::Halves), "");
    }
}
