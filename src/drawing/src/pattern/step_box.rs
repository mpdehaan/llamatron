// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the box under a pattern's grid, a row a setting with a cell a step, under the grid's own steps, as many of its
//! rows as there is room for; and finds the row and step under a character.

use llamatron_model::pages::pattern_cursor::PatternCursor;
use llamatron_model::pages::pattern_rows::PatternRows;
use llamatron_strings::marks;

use crate::drawn::Drawing;
use crate::map::Map;
use crate::pattern_grid::{LabelKind, StepColumns, StepGridRow, StepSpan};
use crate::step_grid::{StepGrid, StepGridPart};
use crate::text::Text;
use crate::viewport::ScrollingList;

/// The line of the box's frame over its rows.
pub(super) const FRAME_LINES: usize = 1;

/// What the box asks of the rows it shows.
pub(super) trait BoxRows {
    fn count(&self) -> usize;

    /// The place among the rows of the one a pattern's cursor is on, while it is in the box.
    fn cursor_row(&self, cursor: &PatternCursor) -> usize;

    fn part(&self, place: usize, steps: StepSpan<'_>, selected: bool) -> StepGridPart;
}

/// The settings of one section of a pattern's steps.
pub(super) struct SectionRows<'a> {
    pub(super) settings: PatternRows<'a>,
    pub(super) names: Vec<&'static str>,
}

impl SectionRows<'_> {
    fn setting_row(&self, name: &str, steps: StepSpan<'_>, selected: bool) -> StepGridRow {
        let rows = &self.settings;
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
            blocked: on_screen.filter(|step| rows.blocked(name, *step)).collect(),
        }
    }
}

impl BoxRows for SectionRows<'_> {
    fn count(&self) -> usize {
        self.names.len()
    }

    fn cursor_row(&self, cursor: &PatternCursor) -> usize {
        cursor.row
    }

    fn part(&self, place: usize, steps: StepSpan<'_>, selected: bool) -> StepGridPart {
        self.setting_row(self.names[place], steps, selected).into()
    }
}

/// Marks the name of the highest row on screen where there are more above it, and of the lowest where there are more
/// below.
fn mark_hidden_rows(on_screen: &mut [StepGridPart], shown: &ScrollingList) {
    let visible = shown.visible_items();
    if let Some(highest) = on_screen.first_mut().filter(|_| visible.start > 0) {
        set_label_kind(highest, LabelKind::MoreAbove);
    }
    if let Some(lowest) = on_screen.last_mut().filter(|_| visible.end < shown.item_count) {
        set_label_kind(lowest, LabelKind::MoreBelow);
    }
}

fn set_label_kind(part: &mut StepGridPart, kind: LabelKind) {
    if let StepGridPart::Row(row) = part {
        row.label_kind = kind;
    }
}

/// The box as it is drawn: its grid, and which of its rows the grid has.
pub(super) struct StepBox {
    grid: StepGrid,
    shown: ScrollingList,
}

/// Where the cursor is as the box shows it: its step, and its row where it is in the box.
#[derive(Clone, Copy)]
pub(super) struct BoxCursor {
    pub(super) step: usize,
    pub(super) row: Option<usize>,
}

impl StepBox {
    /// The box of some rows across the steps on screen, a part of the rows shown.
    pub(super) fn new(
        rows: &dyn BoxRows,
        shown: ScrollingList,
        columns: &StepColumns<'_>,
        cursor: BoxCursor,
    ) -> StepBox {
        let steps = columns.span;
        let row = |place: usize| rows.part(place, steps, cursor.row == Some(place));
        let mut on_screen: Vec<StepGridPart> = shown.visible_items().map(row).collect();
        mark_hidden_rows(&mut on_screen, &shown);
        let grid = StepGrid {
            parts: StepGridPart::framed(on_screen),
            first: steps.first,
            last: steps.last,
            cursor_step: cursor.step,
            beats: steps.beats.clone(),
            widths: columns.widths,
        };
        StepBox { grid, shown }
    }

    /// The box's lines of text, the map told where the cursor's cell is.
    pub(super) fn draw(&self, map: &mut Map) -> Vec<Text> {
        self.grid.draw(map)
    }

    /// The box's shapes over its text, which a drawing contains from a line.
    pub(super) fn add_shapes(&self, drawing: &mut Drawing, top: usize) {
        self.grid.add_shapes(drawing, top);
    }

    /// The place among the box's rows and the step of the cell at a line of the box, from its top, and a column; none
    /// where no cell is there.
    pub(super) fn cell_at(&self, line: usize, column: usize) -> Option<(usize, usize)> {
        let (row, step) = self.grid.cell_at(line, column)?;
        Some((self.shown.visible_items().start + row, step))
    }
}
