// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The list look: rows of cells in aligned columns, used by the sidebar, a list page and a picker alike.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::lights::UiLightId;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::targets::{UiTargetId, UiTargetTable};

/// A list: its columns' headings and widths, its rows, how many rows its box shows where it scrolls inside one, the
/// cursor's row, and the row marked as the one chosen now, such as a picker's current choice.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiListDescription {
    pub headings: Vec<UiListHeading>,
    pub rows: Vec<UiListRow>,
    pub shown_rows: Option<u32>,
    pub cursor: Option<UiTargetId>,
    pub chosen: Option<UiTargetId>,
}

impl UiListDescription {
    /// A list of rows of cells under untitled columns as wide as their widest cell, its rows' targets numbered from a
    /// first, so that a row's place is its first cell's text.
    pub fn of_rows(rows: Vec<Vec<String>>, first: u32) -> UiListDescription {
        let columns = rows.iter().map(Vec::len).max().unwrap_or_default();
        let headings = (0..columns)
            .map(|column| {
                let cells = rows.iter().filter_map(|row| row.get(column));
                let widest = cells.map(|cell| cell.chars().count()).max().unwrap_or_default();
                UiListHeading {
                    title: String::new(),
                    cells: u32::try_from(widest).unwrap_or(u32::MAX),
                }
            })
            .collect();
        let rows = rows
            .into_iter()
            .zip(first..)
            .map(|(cells, target)| UiListRow {
                target: UiTargetId(target),
                cells: cells.into_iter().map(|text| UiListCell { text }).collect(),
                light: None,
                is_new_item: false,
                item_name: None,
            })
            .collect();
        UiListDescription { headings, rows, shown_rows: None, cursor: None, chosen: None }
    }

    /// The target of the row at a place in the list.
    pub fn row_target(&self, row: usize) -> Option<UiTargetId> {
        self.rows.get(row).map(|picked| picked.target)
    }

    /// Every row's target with the place it stands for, a row by its first cell's text.
    pub fn places(&self) -> Vec<(UiTargetId, UiCursorPlace)> {
        let named =
            self.rows.iter().map(|row| (row.target, UiCursorPlace::Row(row.name().to_string())));
        named.collect()
    }

    /// The row the list's own cursor is on.
    pub fn cursor_place(&self) -> Option<UiCursorPlace> {
        UiTargetTable::of(self.places()).place(self.cursor?).cloned()
    }
}

/// A column's heading, and its width in character cells: the widest of its contents.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiListHeading {
    pub title: String,
    pub cells: u32,
}

/// A row: its cells, its light, whether it is the row that adds an item to the list, and the name of the item it stands
/// for where its first cell shows the item by a label of its own, such as the groove named none, shown as no groove.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiListRow {
    pub target: UiTargetId,
    pub cells: Vec<UiListCell>,
    pub light: Option<UiLightId>,
    pub is_new_item: bool,
    pub item_name: Option<String>,
}

impl UiListRow {
    /// The name of the item the row stands for: its own where it has one, else its first cell's text.
    pub fn name(&self) -> &str {
        let first = self.cells.first().map_or("", |cell| cell.text.as_str());
        self.item_name.as_deref().unwrap_or(first)
    }
}

/// One cell's text.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiListCell {
    pub text: String,
}
