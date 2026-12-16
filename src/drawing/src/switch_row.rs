// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row of switches a setting is edited as on a page of its own, as every front end draws it: the remark saying what
//! a step switched on does, then the steps' numbers over their switches, the cursor's step drawn reversed.

use llamatron_model::pages::own_editors::SwitchRow;
use llamatron_strings::{labels, marks};

use crate::frame::FrameEdge;
use crate::map::Map;
use crate::pattern_grid::CELL_WIDTH;
use crate::row_grid::{HeadingStyle, RowGrid, RowGridLine};
use crate::text::Text;

/// The width the row is drawn at: any, since every step is shown and its remark names no steps out of sight.
const ANY_WIDTH: usize = 0;

/// The line of the drawing the switches stand on: under the remark, a blank line, the top rule, the steps' numbers and
/// the rule between.
const SWITCHES_LINE: usize = 5;

/// A row of switches as the setting holds them, its cursor on a step.
pub struct SwitchRowDrawing<'a> {
    pub row: &'a SwitchRow,
    pub switches: &'a [bool],
    pub step: usize,
}

impl SwitchRowDrawing<'_> {
    /// The drawing's lines.
    pub fn lines(&self) -> Vec<Text> {
        self.grid().draw(ANY_WIDTH, &mut Map::default())
    }

    /// The step whose cell is drawn at a character of the drawing, by its line and column from 0; none off the row's
    /// cells.
    pub fn step_on_cell(&self, line: usize, column: usize) -> Option<usize> {
        let step = self.grid().place_at(column).filter(|_| line == SWITCHES_LINE)?;
        (step < self.switches.len()).then_some(step)
    }

    /// The row's grid: the remark, a blank line, then the steps' numbers over their switches between rules.
    fn grid(&self) -> RowGrid {
        let count = self.switches.len();
        let mark = |is_on: &bool| if *is_on { marks::MSG_TOGGLE_ON } else { marks::MSG_TOGGLE_OFF };
        let lines = vec![
            RowGridLine::Heading {
                text: self.row.remark.to_string(),
                style: HeadingStyle::Dim,
                steps_text: String::new(),
            },
            RowGridLine::Drawn(Text::default()),
            RowGridLine::Rule { edge: FrameEdge::Top, count },
            RowGridLine::Row {
                label: labels::MSG_STEP_NUMBER_ROW_LABEL.to_string(),
                cells: (0..count).map(|step| (step, (step + 1).to_string())).collect(),
                selected: None,
                bold: true,
            },
            RowGridLine::Rule { edge: FrameEdge::Between, count },
            RowGridLine::Row {
                label: self.row.label.to_string(),
                cells: self
                    .switches
                    .iter()
                    .map(|is_on| mark(is_on).to_string())
                    .enumerate()
                    .collect(),
                selected: Some(self.step),
                bold: false,
            },
            RowGridLine::Rule { edge: FrameEdge::Bottom, count },
        ];
        RowGrid { lines, cell_width: CELL_WIDTH }
    }
}

#[cfg(test)]
mod tests {
    use llamatron_model::objects::generators::timing::RUSH_STEPS;
    use llamatron_model::pages::own_editors::{EditedRow, OwnEditor};

    use super::*;

    #[test]
    fn a_click_on_a_switch_finds_its_step_and_nothing_off_the_row() {
        let EditedRow::Switches(row) = &OwnEditor::of(RUSH_STEPS.id()).expect("an editor").row;
        let switches = [false, true, false];
        let drawing = SwitchRowDrawing { row, switches: &switches, step: 0 };
        let lines = drawing.lines();
        let on = lines[SWITCHES_LINE].text().find(marks::MSG_TOGGLE_ON).expect("a switch on");
        let column = lines[SWITCHES_LINE].text()[..on].chars().count();
        assert_eq!(drawing.step_on_cell(SWITCHES_LINE, column), Some(1));
        assert_eq!(drawing.step_on_cell(SWITCHES_LINE - 1, column), None, "the numbers' line");
        assert_eq!(drawing.step_on_cell(SWITCHES_LINE, 0), None, "the label");
    }
}
