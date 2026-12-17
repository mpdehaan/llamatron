// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the strip of a draw's slots as a one-row editor's grid: the slots' numbers over their values.

use llamatron_strings::labels;

use crate::drawn::Drawing;
use crate::pattern_grid::RuledLineKind;
use crate::row_grid::{RowGrid, RowGridLine};

const SLOT_CELL_WIDTH: usize = 5;
/// The width a grid's headings fit, none, as the strip has no heading.
const NO_HEADING_WIDTH: usize = 0;

/// The strip of a draw's slots, each slot's value as its cell shows it: a one-row editor's grid of the slots' numbers,
/// bold, over their values.
pub fn slot_strip(values: &[String]) -> Drawing {
    let row = |label: &str, text: &dyn Fn(usize) -> String, bold: bool| RowGridLine::Row {
        label: label.to_string(),
        cells: (0..values.len()).map(|slot| (slot, text(slot))).collect(),
        selected: None,
        bold,
    };
    let lines = vec![
        RowGridLine::Rule(RuledLineKind::Top),
        row(labels::MSG_DRAW_STRIP_SLOT_ROW, &|slot| (slot + 1).to_string(), true),
        RowGridLine::Rule(RuledLineKind::Inner),
        row(labels::MSG_DRAW_STRIP_VALUE_ROW, &|slot| values[slot].clone(), false),
        RowGridLine::Rule(RuledLineKind::Bottom),
    ];
    RowGrid { lines, cell_width: SLOT_CELL_WIDTH, count: values.len().max(1) }
        .drawing(NO_HEADING_WIDTH)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drawn::Role;

    #[test]
    fn a_draws_slots_are_framed_in_lines_with_no_box_character() {
        let values: Vec<String> = ["3", "", "-12"].map(String::from).to_vec();
        let drawing = slot_strip(&values);
        assert!(!drawing.has_box_character());
        let (rules, sides) = (3, 2);
        let lines =
            drawing.lines_of(Role::GridFrame).len() + drawing.lines_of(Role::GridLine).len();
        assert_eq!(
            lines,
            rules + sides + values.len(),
            "a line after the label and between the cells"
        );
        assert!(drawing.lines.iter().any(|line| line.contains("-12")));
    }
}
