// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The slots of a draw on the Draws page, as a field of cells, drawn as the session draws a strip of slots.

use llamatron_session::drawing::slot_strip::{slots_fitting, SlotStrip};
use llamatron_session::drawing::viewport::center_item;

use crate::fields::controls::{
    cell_under_cursor, cells_keys, DrawOptions, FieldControl, RowDrawing,
};
use crate::fields::field::{Field, KeyContext};
use crate::keys::shown::KeyItem;
use crate::prelude::*;

/// The line of the strip's drawing its values stand on.
const VALUES_LINE: usize = 4;

#[derive(Clone, Debug)]
pub(crate) struct StripControl {
    pub(crate) cells: Vec<Field>,
    pub(crate) lit: Option<usize>,
}

impl FieldControl for StripControl {
    fn cloned(&self) -> Box<dyn FieldControl> {
        Box::new(self.clone())
    }

    fn lines(&self, strip: &Field, options: &DrawOptions<'_>, drawing: RowDrawing) -> Vec<Text> {
        let cursor = cell_under_cursor(strip, options, drawing.is_selected);
        let count = slots_fitting(drawing.width).min(self.cells.len()).max(1);
        let first = cursor.map_or(0, |cell| center_item(self.cells.len(), cell, count).start);
        let values: Vec<String> = self.cells.iter().map(|cell| cell.value().to_string()).collect();
        let strip = SlotStrip {
            values: &values,
            first,
            count,
            cursor,
            lit: self.lit,
            has_cursor: drawing.is_selected,
        };
        strip.lines()
    }

    fn cursor_line(&self) -> usize {
        VALUES_LINE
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
