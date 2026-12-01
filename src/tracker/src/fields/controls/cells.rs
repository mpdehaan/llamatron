// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row of settings side by side under one label, the cell under the cursor reversed.

use llamatron_strings::{legends, marks};

use crate::fields::controls::{
    cell_style, cell_under_cursor, cells_keys, label_style, ljust, Control, FieldPlace, Looks,
};
use crate::fields::field::{Field, KeysAt};
use crate::ui::drawing::{cursor_text, padded, Style};
use crate::ui::keys::KeyItem;
use crate::ui::text::Text;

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

    fn lines(&self, row: &Field, looks: &Looks<'_>, place: FieldPlace) -> Vec<Text> {
        let open = false;
        let label = ljust(&row.drawn_label(open), place.label_width);
        let mut line = Text::default();
        line.append_text(&cursor_text(place.here));
        line.append(&label, label_style(place.here));
        let cell_here = cell_under_cursor(row, looks, place.here);
        for (at, cell) in row.cells.iter().enumerate() {
            line.append(&padded(cell.value()), cell_style(cell_here == Some(at)));
            if cell.enter_what == legends::What::CHOOSE {
                line.append(marks::MSG_PICKER_MARK, Style::DIM);
            }
            line.append(CELL_GAP, Style::PLAIN);
        }
        vec![line]
    }

    fn may_leave_a_gap(&self) -> bool {
        false
    }

    fn is_cells(&self) -> bool {
        true
    }

    fn steps_cells(&self) -> bool {
        self.stepped
    }

    fn row_keys(&self, row: &Field, at: &KeysAt) -> Vec<KeyItem> {
        cells_keys(row, at)
    }
}
