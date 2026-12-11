// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The list look: rows of cells in aligned columns, used by the sidebar, a list page and a picker alike.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::lights::LightId;
use crate::window::cursor_place::CursorPlace;
use crate::window::targets::{TargetId, TargetTable};

/// A list: its columns' headings and widths, its rows, how many rows its box shows where it scrolls inside one, and
/// the cursor's row.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ListDescription {
    pub headings: Vec<ListHeading>,
    pub rows: Vec<ListRow>,
    pub shown_rows: Option<u32>,
    pub cursor: Option<TargetId>,
}

impl ListDescription {
    /// Every row's target with the place it stands for, a row by its first cell's text.
    pub fn places(&self) -> Vec<(TargetId, CursorPlace)> {
        let named =
            self.rows.iter().map(|row| (row.target, CursorPlace::Row(row.name().to_string())));
        named.collect()
    }

    /// The row the list's own cursor is on.
    pub fn cursor_place(&self) -> Option<CursorPlace> {
        TargetTable::of(self.places()).place(self.cursor?).cloned()
    }
}

/// A column's heading, and its width in character cells: the widest of its contents.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ListHeading {
    pub title: String,
    pub cells: u32,
}

/// A row: its cells, its light, and whether it is the row that adds an item to the list.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ListRow {
    pub target: TargetId,
    pub cells: Vec<ListCell>,
    pub light: Option<LightId>,
    pub is_new_item: bool,
}

impl ListRow {
    /// The row's first cell's text, which names it.
    pub fn name(&self) -> &str {
        self.cells.first().map_or("", |cell| cell.text.as_str())
    }
}

/// One cell's text.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ListCell {
    pub text: String,
}
