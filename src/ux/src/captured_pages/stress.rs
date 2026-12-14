// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The stress table, the speed harness's largest page: 1,300 cells, every one of which changes on any key.

use crate::captured_pages::constants::{
    STRESS_CELL_CELLS, STRESS_COLUMNS, STRESS_FIRST_COLUMN, STRESS_FIRST_TARGET, STRESS_ROWS,
    STRESS_VALUES,
};
use crate::description::list::{UiListCell, UiListDescription, UiListHeading, UiListRow};
use crate::window::targets::UiTargetId;

/// How many keys have been pressed on the stress table, which every cell counts on from.
#[derive(Default)]
pub struct UiStressTable {
    presses: u32,
}

impl UiStressTable {
    /// A key changes every cell.
    pub fn press(&mut self) {
        self.presses += 1;
    }

    /// The table as a list: a column a letter, a row a target, each cell a number of three digits.
    pub fn describe(&self) -> UiListDescription {
        let letters = (STRESS_FIRST_COLUMN..).take(STRESS_COLUMNS as usize);
        let headings = letters
            .map(|letter| UiListHeading { title: letter.to_string(), cells: STRESS_CELL_CELLS });
        let rows = (0..STRESS_ROWS).map(|row| UiListRow {
            target: UiTargetId(STRESS_FIRST_TARGET + row),
            cells: (0..STRESS_COLUMNS).map(|column| self.cell(row, column)).collect(),
            light: None,
            is_new_item: false,
            item_name: None,
        });
        UiListDescription {
            headings: headings.collect(),
            rows: rows.collect(),
            shown_rows: None,
            cursor: None,
            chosen: None,
        }
    }

    fn cell(&self, row: u32, column: u32) -> UiListCell {
        let value = (row * STRESS_COLUMNS + column + self.presses) % STRESS_VALUES;
        UiListCell { text: format!("{value:0width$}", width = STRESS_CELL_CELLS as usize) }
    }
}
