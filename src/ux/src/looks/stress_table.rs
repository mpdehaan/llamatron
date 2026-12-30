// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The stress table, the speed harness's largest page: 1,300 cells, every one of which changes at each description, so
//! on any key.

use crate::description::list::{UiListDescription, UiListHeading, UiListRow};
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The stress table: 1,300 cells.
const STRESS_ROWS: u32 = 50;
const STRESS_COLUMNS: u32 = 26;
/// The stress table's columns are headed by letters, from this one on.
const STRESS_FIRST_COLUMN: char = 'A';
/// Each cell shows a number of three digits, counting on as the window is described again.
const STRESS_VALUES: u32 = 1000;
const STRESS_CELL_CELLS: u32 = 3;

/// The table as a list at a description of the window, counted from its first: a column a letter, a row a target, each
/// cell a number of three digits.
pub fn describe_stress_table(revision: u64) -> UiListDescription {
    let letters = (STRESS_FIRST_COLUMN..).take(STRESS_COLUMNS as usize);
    let headings = letters.map(|letter| UiListHeading::new(&letter.to_string(), STRESS_CELL_CELLS));
    let count = u32::try_from(revision % u64::from(STRESS_VALUES)).unwrap_or_default();
    let rows = (0..STRESS_ROWS).map(|row| UiListRow {
        target: UiTargetId(UiTargetRange::StressTable.first() + row),
        cells: (0..STRESS_COLUMNS).map(|column| cell(row, column, count)).collect(),
        light: None,
        is_new_item: false,
        item_name: None,
        icon: None,
        group: None,
        mark: None,
        heading: None,
        tint: None,
        button: None,
    });
    UiListDescription {
        headings: headings.collect(),
        rows: rows.collect(),
        shown_rows: None,
        cursor: None,
        chosen: None,
    }
}

fn cell(row: u32, column: u32, count: u32) -> String {
    let value = (row * STRESS_COLUMNS + column + count) % STRESS_VALUES;
    format!("{value:0width$}", width = STRESS_CELL_CELLS as usize)
}
