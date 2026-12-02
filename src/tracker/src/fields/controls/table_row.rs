// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row of a table of settings: its label in its column, then each cell as wide as its column, the cell under the
//! cursor reversed; the table's first row draws the table's caption and its columns' headings above itself.

use crate::fields::controls::{
    cell_style, cell_under_cursor, cells_keys, label_style, map_each, Control, DrawOptions,
    RowDrawing, TABLE_CELL_GAP,
};
use crate::fields::field::{Field, KeysAt};
use crate::keys::shown::KeyItem;
use crate::screen::drawing::{cursor_text, Style, SPACE};
use crate::screen::text::{cell_width, padded, Text};
use crate::widgets::panels::table::picker_suffix;

/// What stands above a table's first row: the table's caption, over the rows' labels, and each column's heading.
#[derive(Clone, Debug)]
pub(crate) struct Caption {
    pub(crate) text: String,
    pub(crate) headings: Vec<String>,
}

#[derive(Clone, Debug)]
pub(crate) struct TableRowControl {
    pub(crate) cells: Vec<Field>,
    /// Each column's width in cells.
    pub(crate) widths: Vec<usize>,
    /// The caption the row draws above itself, where it is the table's first.
    pub(crate) caption: Option<Caption>,
    /// What the row says it does, shown under its table while the cursor is on it, as a Mod Matrix lane's route.
    pub(crate) remark: Option<String>,
}

impl TableRowControl {
    /// The line above the table's first row: its caption, then each column's heading as wide as its column.
    fn caption_line(&self, caption: &Caption, label_width: usize) -> Text {
        let selected = false;
        let mut line = Text::default();
        line.append_text(&cursor_text(selected));
        line.append(&padded(&caption.text, label_width), Style::BOLD);
        for (at, heading) in caption.headings.iter().enumerate() {
            let room = self.widths.get(at).copied().unwrap_or(0);
            line.append(&padded(heading, room), Style::BOLD);
            line.append(TABLE_CELL_GAP, Style::PLAIN);
        }
        line
    }

    /// The row itself: the cursor's mark, its label in its column, then each cell as wide as its column.
    fn row_line(&self, row: &Field, looks: &DrawOptions<'_>, place: RowDrawing) -> Text {
        let label = padded(&row.display_label(), place.label_width);
        let mut line = Text::default();
        line.append_text(&cursor_text(place.is_selected));
        line.append(&label, label_style(place.is_selected));
        let cell_here = cell_under_cursor(row, looks, place.is_selected);
        for (at, cell) in self.cells.iter().enumerate() {
            line.append(cell.value(), cell_style(cell_here == Some(at)));
            let mut used = cell_width(cell.value());
            if cell.opens_picker() {
                let mark = picker_suffix();
                line.append(&mark, Style::DIM);
                used += cell_width(&mark);
            }
            let room = self.widths.get(at).copied().unwrap_or(used);
            line.append(&SPACE.repeat(room.saturating_sub(used)), Style::PLAIN);
            line.append(TABLE_CELL_GAP, Style::PLAIN);
        }
        line
    }
}

impl Control for TableRowControl {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(self.clone())
    }

    fn lines(&self, row: &Field, looks: &DrawOptions<'_>, place: RowDrawing) -> Vec<Text> {
        let mut lines = Vec::new();
        if let Some(caption) = &self.caption {
            lines.push(self.caption_line(caption, place.label_width));
        }
        lines.push(self.row_line(row, looks, place));
        lines
    }

    fn cursor_line(&self) -> usize {
        usize::from(self.caption.is_some())
    }

    fn allows_gap_below(&self) -> bool {
        false
    }

    fn is_cells(&self) -> bool {
        true
    }

    fn cells(&self) -> &[Field] {
        &self.cells
    }

    fn map_cells(&mut self, change: &dyn Fn(Field) -> Field) {
        map_each(&mut self.cells, change);
    }

    fn row_keys(&self, _row: &Field, at: &KeysAt) -> Vec<KeyItem> {
        cells_keys(&self.cells, at)
    }

    fn is_table_row(&self) -> bool {
        true
    }

    fn remark(&self) -> Option<&str> {
        self.remark.as_deref()
    }
}
