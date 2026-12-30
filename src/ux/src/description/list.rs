// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The list look: rows of cells in aligned columns, used by the sidebar, a list page and a picker alike.

use llamatron_core::editing::icon::Icon;
use llamatron_model::pages::lists::{row_ids, ListGroupKind};
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::text::window::MSG_WINDOW_ADD_ROW;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::lights::UiLightId;
use crate::window::targets::{UiTargetId, UiTargetTable};

/// The lines over a list's rows, where its columns have titles: a heading row, or the heading of the box it scrolls in.
const LIST_HEADING_LINES: u32 = 1;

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
                UiListHeading::new("", u32::try_from(widest).unwrap_or(u32::MAX))
            })
            .collect();
        let rows = rows
            .into_iter()
            .zip(first..)
            .map(|(cells, target)| UiListRow {
                target: UiTargetId(target),
                cells,
                light: None,
                is_new_item: false,
                item_name: None,
                icon: None,
                group: None,
                mark: None,
                heading: None,
                tint: None,
                button: None,
            })
            .collect();
        UiListDescription { headings, rows, shown_rows: None, cursor: None, chosen: None }
    }

    /// A list a page adds to, such as a clip's patterns: each name a row under its title, as wide as the widest of
    /// them and the title, and the row that adds one last, its rows' targets numbered from a first.
    pub fn adding(title: &str, names: Vec<String>, first: u32) -> UiListDescription {
        let mut rows: Vec<Vec<String>> = names.into_iter().map(|name| vec![name]).collect();
        rows.push(vec![MSG_WINDOW_ADD_ROW.to_string()]);
        let mut list = UiListDescription::of_rows(rows, first).with_titles(&[title]);
        if let Some(new_row) = list.rows.last_mut() {
            new_row.is_new_item = true;
        }
        list
    }

    /// The list with its columns under titles, each column as wide as its title where that is wider than its cells.
    pub fn with_titles(mut self, titles: &[&str]) -> UiListDescription {
        for (heading, title) in self.headings.iter_mut().zip(titles) {
            let title_cells = u32::try_from(title.chars().count()).unwrap_or(u32::MAX);
            *heading = UiListHeading::new(title, heading.cells.max(title_cells));
        }
        self
    }

    /// The lines the list takes on a page: those above its first row, then its rows, or as many as its box shows.
    pub fn lines(&self) -> u32 {
        let rows = u32::try_from(self.rows.len()).unwrap_or(u32::MAX);
        self.lines_above_rows() + self.shown_rows.unwrap_or(rows)
    }

    /// The lines over the list's first row: none where its columns have no titles.
    pub fn lines_above_rows(&self) -> u32 {
        let has_titles = self.headings.iter().any(|heading| !heading.title.is_empty());
        if has_titles {
            LIST_HEADING_LINES
        } else {
            0
        }
    }

    /// The target of the row at a place in the list.
    pub fn row_target(&self, row: usize) -> Option<UiTargetId> {
        self.rows.get(row).map(|picked| picked.target)
    }

    /// Every row's target with the place it stands for: a group's heading by its group, the row that adds an item as
    /// itself, any other row by its identity among those others, so that two rows of one name are two places.
    pub fn places(&self) -> Vec<(UiTargetId, Focus)> {
        let items = self.rows.iter().filter(|row| row.is_item()).map(UiListRow::name);
        let mut item_places = row_ids(items).into_iter().map(Focus::Row);
        let mut place = |row: &UiListRow| match &row.group {
            Some(group) => Some(Focus::Group(group.clone())),
            None if row.is_new_item => Some(Focus::NewItem),
            None => item_places.next(),
        };
        self.rows.iter().filter_map(|row| Some((row.target, place(row)?))).collect()
    }

    /// The row the list's own cursor is on.
    pub fn cursor_place(&self) -> Option<Focus> {
        UiTargetTable::of(self.places()).place(self.cursor?).cloned()
    }

    /// The group's heading whose mark a target stands for; none for any other target.
    pub fn marked_group(&self, target: UiTargetId) -> Option<Focus> {
        let row = self
            .rows
            .iter()
            .find(|row| row.mark.as_ref().map(|mark| mark.target) == Some(target))?;
        row.group.clone().map(Focus::Group)
    }
}

/// A column's heading, its width in character cells, the widest of its contents, whether a line is at the column's
/// left, as at a settings page's column's (3105), and whether its cells are numbers, each ending at the column's right.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiListHeading {
    pub title: String,
    pub cells: u32,
    pub is_ruled: bool,
    pub is_number: bool,
}

impl UiListHeading {
    /// A heading with its title over a column of texts as wide as a number of cells, with no line at its left.
    pub fn new(title: &str, cells: u32) -> UiListHeading {
        UiListHeading { title: title.to_string(), cells, is_ruled: false, is_number: false }
    }
}

/// A row: its cells, its light, whether it is the row that adds an item to the list, the name of the item it stands
/// for where its first cell shows the item by a label of its own, such as the groove named none, shown as no groove,
/// the picture at its end, such as a pattern's kind, and the group of rows whose heading it is, its first cell the
/// heading marked open or folded, where it is one, with the mark a person clicks to fold or open it; the heading
/// drawn over it, no place of the cursor's, where it is the first row of a group of a picker's; the tint it is drawn in,
/// where it takes one; and the button at its end, where it has one.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiListRow {
    pub target: UiTargetId,
    pub cells: Vec<String>,
    pub light: Option<UiLightId>,
    pub is_new_item: bool,
    pub item_name: Option<String>,
    pub icon: Option<Icon>,
    pub group: Option<ListGroupKind>,
    pub mark: Option<UiListMark>,
    pub heading: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tint: Option<UiRowTint>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub button: Option<UiRowButton>,
}

/// The button at the end of a list's row, which a click presses in place of the row: its own target, its text, what it
/// says under the pointer, and whether it can be pressed.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiRowButton {
    pub target: UiTargetId,
    pub title: String,
    pub hint: String,
    pub is_enabled: bool,
}

/// The tint of a list's row: that of a choice that cannot be taken where the cursor is, or of the row that adds an item
/// where there is none to add.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiRowTint {
    Unavailable,
}

/// The mark at the start of a group's heading, open or folded, which a click on folds or opens the group (3438 A), a
/// click on the rest of the heading only moving the cursor there: its own target and its text, the first cell's start.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiListMark {
    pub target: UiTargetId,
    pub text: String,
}

impl UiListRow {
    /// The name of the item the row stands for: its own where it has one, else its first cell's text.
    pub fn name(&self) -> &str {
        let first = self.cells.first().map_or("", String::as_str);
        self.item_name.as_deref().unwrap_or(first)
    }

    /// Whether the row stands for an item of the list, neither a group's heading nor the row that adds one.
    pub fn is_item(&self) -> bool {
        self.group.is_none() && !self.is_new_item
    }

    /// Whether the row adds an item to the list now: false where it is gray, there being none to add.
    pub fn adds_item(&self) -> bool {
        self.is_new_item && self.tint.is_none()
    }
}
