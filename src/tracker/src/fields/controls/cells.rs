// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row of settings side by side under one label, the cell under the cursor reversed.

use llamatron_strings::marks;

use crate::fields::controls::{
    cell_style, cell_under_cursor, cells_keys, label_style, pad_right, Control, DrawOptions,
    RowDrawing,
};
use crate::fields::field::{Field, KeysAt};
use crate::keys::shown::KeyItem;
use crate::screen::drawing::{cursor_text, padded, Style};
use crate::screen::text::Text;

/// The space after each cell.
const CELL_GAP: &str = "  ";

#[derive(Clone, Debug)]
pub(crate) struct CellsControl {
    /// Whether `[` and `]` step the cell under the cursor, as a drift's two versions of a value do.
    pub(crate) stepped: bool,
}

impl Control for CellsControl {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(self.clone())
    }

    fn lines(&self, row: &Field, looks: &DrawOptions<'_>, place: RowDrawing) -> Vec<Text> {
        let open = false;
        let label = pad_right(&row.display_label(open), place.label_width);
        let mut line = Text::default();
        line.append_text(&cursor_text(place.is_selected));
        line.append(&label, label_style(place.is_selected));
        let cell_here = cell_under_cursor(row, looks, place.is_selected);
        for (at, cell) in row.cells.iter().enumerate() {
            line.append(&padded(cell.value()), cell_style(cell_here == Some(at)));
            if cell.opens_picker() {
                line.append(marks::MSG_PICKER_MARK, Style::DIM);
            }
            line.append(CELL_GAP, Style::PLAIN);
        }
        vec![line]
    }

    fn allows_gap_below(&self) -> bool {
        false
    }

    fn is_cells(&self) -> bool {
        true
    }

    fn cells_are_steppable(&self) -> bool {
        self.stepped
    }

    fn row_keys(&self, row: &Field, at: &KeysAt) -> Vec<KeyItem> {
        cells_keys(row, at)
    }
}
