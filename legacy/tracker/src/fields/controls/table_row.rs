// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row of a table of settings.

use llamatron_session::drawing::text::{cell_width, padded};
use llamatron_session::drawing::{cursor_text, Styles, SPACE};

use crate::fields::controls::{
    cell_style, cell_under_cursor, cells_keys, label_style, DrawOptions, FieldControl, RowDrawing,
    TABLE_CELL_GAP,
};
use crate::fields::field::{Field, KeyContext};
use crate::keys::shown::KeyItem;
use crate::prelude::*;
use crate::widgets::panels::table::picker_suffix;

#[derive(Clone, Debug)]
pub(crate) struct Caption {
    pub(crate) text: String,
    pub(crate) headings: Vec<String>,
}

#[derive(Clone, Debug)]
pub(crate) struct TableRowControl {
    pub(crate) cells: Vec<Field>,
    pub(crate) widths: Vec<usize>,
    pub(crate) caption: Option<Caption>,
    pub(crate) remark: Option<String>,
}

impl TableRowControl {
    fn caption_line(&self, caption: &Caption, label_width: usize) -> Text {
        let selected = false;
        let mut line = Text::default();
        line.append_text(&cursor_text(selected));
        line.append(&padded(&caption.text, label_width), Styles::BOLD);
        for (at, heading) in caption.headings.iter().enumerate() {
            let column_width = self.widths.get(at).copied().unwrap_or(0);
            line.append(&padded(heading, column_width), Styles::BOLD);
            line.append(TABLE_CELL_GAP, Styles::PLAIN);
        }
        line
    }

    fn row_line(&self, row: &Field, options: &DrawOptions<'_>, drawing: RowDrawing) -> Text {
        let label = padded(&row.display_label(), drawing.label_width);
        let mut line = Text::default();
        line.append_text(&cursor_text(drawing.is_selected));
        line.append(&label, label_style(drawing.is_selected));
        let cell_with_cursor = cell_under_cursor(row, options, drawing.is_selected);
        for (at, cell) in self.cells.iter().enumerate() {
            line.append(cell.value(), cell_style(cell_with_cursor == Some(at)));
            let mut used_width = cell_width(cell.value());
            if cell.opens_picker() {
                let mark = picker_suffix();
                line.append(&mark, Styles::DIM);
                used_width += cell_width(&mark);
            }
            let column_width = self.widths.get(at).copied().unwrap_or(used_width);
            line.append(&SPACE.repeat(column_width.saturating_sub(used_width)), Styles::PLAIN);
            line.append(TABLE_CELL_GAP, Styles::PLAIN);
        }
        line
    }
}

impl FieldControl for TableRowControl {
    fn cloned(&self) -> Box<dyn FieldControl> {
        Box::new(self.clone())
    }

    fn lines(&self, row: &Field, options: &DrawOptions<'_>, drawing: RowDrawing) -> Vec<Text> {
        let mut lines = Vec::new();
        if let Some(caption) = &self.caption {
            lines.push(self.caption_line(caption, drawing.label_width));
        }
        lines.push(self.row_line(row, options, drawing));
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

    fn row_keys(&self, _row: &Field, at: &KeyContext) -> Vec<KeyItem> {
        cells_keys(&self.cells, at)
    }

    fn is_table_row(&self) -> bool {
        true
    }

    fn remark(&self) -> Option<&str> {
        self.remark.as_deref()
    }
}
