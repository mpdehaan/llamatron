// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row with several settings side by side.

use llamatron_session::drawing::{cursor_text, padded, Styles};

use crate::fields::controls::{
    cell_style, cell_under_cursor, cells_keys, label_style, pad_right, DrawOptions, FieldControl,
    RowDrawing,
};
use crate::fields::field::{Field, KeyContext};
use crate::keys::shown::KeyItem;
use crate::prelude::*;

const CELL_GAP: &str = "  ";

#[derive(Clone, Debug)]
pub(crate) struct CellsControl {
    pub(crate) cells: Vec<Field>,
}

impl FieldControl for CellsControl {
    fn cloned(&self) -> Box<dyn FieldControl> {
        Box::new(self.clone())
    }

    fn lines(&self, row: &Field, options: &DrawOptions<'_>, drawing: RowDrawing) -> Vec<Text> {
        let label = pad_right(&row.display_label(), drawing.label_width);
        let mut line = Text::default();
        line.append_text(&cursor_text(drawing.is_selected));
        line.append(&label, label_style(drawing.is_selected));
        let cell_with_cursor = cell_under_cursor(row, options, drawing.is_selected);
        for (at, cell) in self.cells.iter().enumerate() {
            line.append(&padded(cell.value()), cell_style(cell_with_cursor == Some(at)));
            if cell.opens_picker() {
                line.append(marks::MSG_PICKER_MARK, Styles::DIM);
            }
            line.append(CELL_GAP, Styles::PLAIN);
        }
        vec![line]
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
}
