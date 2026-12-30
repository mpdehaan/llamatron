// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the box of a section's settings under a piano roll: a row a setting with a cell a step, under the roll's own
//! steps, as many of its rows as there is room for; and finds the setting and step under a character.

use llamatron_model::pages::pattern_rows::box_lines::BoxLine;
use llamatron_model::pages::pattern_rows::PatternRows;
use llamatron_strings::marks;

use crate::drawn::Drawing;
use crate::map::Map;
use crate::pattern_grid::{LabelKind, PatternGridWidths, StepGridRow, StepSpan};
use crate::step_grid::{StepGrid, StepGridPart};
use crate::text::Text;
use crate::viewport::ScrollingList;
use crate::whole_row_choice::WholeRowChoice;

/// The line of the box's frame over its rows.
pub const FRAME_LINES: usize = 1;

/// The box as it is drawn: its grid, and which of the section's rows the grid has.
pub struct StepBox {
    grid: StepGrid,
    shown: ScrollingList,
}

/// Where the cursor is as the box shows it: its step, and its row where it is in the box.
#[derive(Clone, Copy)]
pub struct BoxCursor {
    pub step: usize,
    pub row: Option<usize>,
}

/// A setting's row, a cell a step, and whether the cursor is in it.
fn setting_row(
    rows: &PatternRows<'_>,
    name: &str,
    steps: StepSpan<'_>,
    selected: bool,
) -> StepGridRow {
    let cell = |step: usize| {
        if rows.blocked(name, step) {
            marks::MSG_BLOCKED_CELL.to_string()
        } else {
            rows.shown_value(name, step)
        }
    };
    let on_screen = steps.first..steps.last;
    StepGridRow {
        label: rows.label(name),
        label_kind: LabelKind::Plain,
        cells: on_screen.clone().map(cell).collect(),
        first: steps.first,
        selected,
        blocked: on_screen.clone().filter(|step| rows.blocked(name, *step)).collect(),
        inherited: on_screen.filter(|step| rows.is_inherited(name, *step)).collect(),
        hits: Vec::new(),
    }
}

fn box_part(
    rows: &PatternRows<'_>,
    line: BoxLine,
    steps: StepSpan<'_>,
    is_selected: bool,
) -> StepGridPart {
    match line {
        BoxLine::Steps(name) => setting_row(rows, name, steps, is_selected).into(),
        BoxLine::Clip(setting) => StepGridPart::Choice(WholeRowChoice {
            label: rows.line_label(line),
            value: rows.clip_value(setting),
            is_selected,
        }),
    }
}

impl StepBox {
    /// The box of some lines across the steps on screen, a part of its lines shown.
    pub fn new(
        rows: &PatternRows<'_>,
        (box_lines, shown): (&[BoxLine], ScrollingList),
        (steps, widths): (StepSpan<'_>, PatternGridWidths),
        cursor: BoxCursor,
    ) -> StepBox {
        let row = |place: usize| box_part(rows, box_lines[place], steps, cursor.row == Some(place));
        let grid = StepGrid {
            parts: StepGridPart::framed(shown.visible_items().map(row)),
            first: steps.first,
            last: steps.last,
            cursor_step: cursor.step,
            beats: steps.beats.clone(),
            widths,
        };
        StepBox { grid, shown }
    }

    /// The box's lines of text, the map told where the cursor's cell is.
    pub fn draw(&self, map: &mut Map) -> Vec<Text> {
        self.grid.draw(map)
    }

    /// The box's shapes over its text, which a drawing contains from a line.
    pub fn add_shapes(&self, drawing: &mut Drawing, top: usize) {
        self.grid.add_shapes(drawing, top);
    }

    /// The place of the setting among the section's and the step of the cell at a line of the box, from its top, and a
    /// column; none where no cell is there.
    pub fn cell_at(&self, line: usize, column: usize) -> Option<(usize, usize)> {
        let (row, step) = self.grid.cell_at(line, column)?;
        Some((self.shown.visible_items().start + row, step))
    }
}
