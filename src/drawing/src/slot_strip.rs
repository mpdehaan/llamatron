// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the strip of a draw's slots: a row of the slots' numbers over a row of their values, as text, and its frame
//! and the lines between its cells as shapes under the text.

use llamatron_strings::labels;

use crate::drawn::{Drawing, Role};
use crate::pattern_grid::{ruled_frame, RuledLineKind};
use crate::text::Text;
use crate::theme::style_of;
use crate::{fit, fit_aligned, Align, SPACE};

/// The blank columns left of the strip's frame.
const STRIP_INDENT: usize = 4;
const LABEL_WIDTH: usize = 7;
const CELL_WIDTH: usize = 5;
const BAR_WIDTH: usize = 1;
/// The strip's lines from its top: a blank, the top rule, the numbers, the rule under them, the values and the bottom
/// rule.
const RULES: [(u32, RuledLineKind); 3] =
    [(1, RuledLineKind::Top), (3, RuledLineKind::Inner), (5, RuledLineKind::Bottom)];

/// A row of the strip: its label, dim, after a blank, then each cell's text right-aligned before a blank, in a role,
/// the places of the frame's bars left blank for their shapes.
fn row(label: &str, cells: impl Iterator<Item = String>, role: Role) -> Text {
    let mut line = Text::plain(&SPACE.repeat(STRIP_INDENT + BAR_WIDTH));
    line.append(&fit(&format!("{SPACE}{label}"), LABEL_WIDTH), style_of(Role::Remark));
    for cell in cells {
        line.append(SPACE, style_of(Role::Plain));
        let shown = fit_aligned(&cell, CELL_WIDTH - BAR_WIDTH, Align::Right);
        line.append(&format!("{shown}{SPACE}"), style_of(role));
    }
    line
}

/// The columns of the strip's bars, left to right: its left side, after the label, and after each slot.
fn bar_columns(count: usize) -> Vec<usize> {
    let first_cell = STRIP_INDENT + BAR_WIDTH + LABEL_WIDTH + BAR_WIDTH;
    let after_cells =
        (0..=count).map(|slot| first_cell + slot * (CELL_WIDTH + BAR_WIDTH) - BAR_WIDTH);
    std::iter::once(STRIP_INDENT).chain(after_cells).collect()
}

/// The strip of a draw's slots, each slot's value as its cell shows it: the slots' numbers, dim, over their values,
/// framed and divided by lines.
pub fn slot_strip(values: &[String]) -> Drawing {
    let numbers = (1..=values.len()).map(|slot| slot.to_string());
    let lines = [
        Text::default(),
        Text::default(),
        row(labels::MSG_DRAW_STRIP_SLOT_ROW, numbers, Role::Remark),
        Text::default(),
        row(labels::MSG_DRAW_STRIP_VALUE_ROW, values.iter().cloned(), Role::Plain),
        Text::default(),
    ];
    let mut drawing = Drawing::from_lines(&lines);
    drawing.primitives.extend(ruled_frame(&RULES, &bar_columns(values.len().max(1))));
    drawing.widen_to_shapes();
    drawing
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn a_draws_slots_stand_indented_below_a_blank_their_labels_dim_and_values_right_aligned() {
        let values: Vec<String> = ["3", "-12"].map(String::from).to_vec();
        let drawing = slot_strip(&values);
        assert!(drawing.lines[0].trim().is_empty(), "a blank line above the strip");
        let (value_line, labeled_rows) = (4, 2);
        let first_cell = STRIP_INDENT + BAR_WIDTH + LABEL_WIDTH + BAR_WIDTH;
        let cell: String =
            drawing.lines[value_line].chars().skip(first_cell).take(CELL_WIDTH).collect();
        assert_eq!(cell, "   3 ", "right-aligned before a blank");
        let labels = drawing
            .runs_of(Role::Remark)
            .filter(|run| run.column as usize == STRIP_INDENT + BAR_WIDTH);
        assert_eq!(labels.count(), labeled_rows, "both labels dim, after the indent and the side");
    }
}
