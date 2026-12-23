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

/// The lines over a list's rows: a heading row; or, over a list scrolling in a box, its title, the blank line under it
/// and the blank line at the top inside the box, as the page draws them.
const LIST_HEADING_LINES: u32 = 1;
const BOXED_LIST_TITLE_LINES: u32 = 3;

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
            })
            .collect();
        UiListDescription { headings, rows, shown_rows: None, cursor: None, chosen: None }
    }

    /// A list a page adds to, such as a clip's patterns: each name a row under its title, as wide as the widest of
    /// them and the title, and the row that adds one last, its rows' targets numbered from a first.
    pub fn adding(title: &str, names: Vec<String>, first: u32) -> UiListDescription {
        let mut rows: Vec<Vec<String>> = names.into_iter().map(|name| vec![name]).collect();
        rows.push(vec![MSG_WINDOW_ADD_ROW.to_string()]);
        let mut list = UiListDescription::of_rows(rows, first);
        let widest = list.headings.first().map_or(0, |heading| heading.cells);
        let cells = widest.max(u32::try_from(title.chars().count()).unwrap_or(u32::MAX));
        list.headings = vec![UiListHeading::new(title, cells)];
        if let Some(new_row) = list.rows.last_mut() {
            new_row.is_new_item = true;
        }
        list
    }

    /// The lines the list takes on a page: those above its first row, then its rows, or as many as its box shows.
    pub fn lines(&self) -> u32 {
        let rows = u32::try_from(self.rows.len()).unwrap_or(u32::MAX);
        self.lines_above_rows() + self.shown_rows.unwrap_or(rows)
    }

    /// The lines over the list's first row: none where its columns have no titles; else its heading row, or where it
    /// scrolls in a box, its title, the blank line under it and the blank line inside the box.
    pub fn lines_above_rows(&self) -> u32 {
        let has_titles = self.headings.iter().any(|heading| !heading.title.is_empty());
        match (has_titles, self.shown_rows) {
            (false, _) => 0,
            (true, None) => LIST_HEADING_LINES,
            (true, Some(_)) => BOXED_LIST_TITLE_LINES,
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

/// A column's heading, its width in character cells, the widest of its contents, and whether a line stands at the
/// column's left, as at a settings page's column's (3105).
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiListHeading {
    pub title: String,
    pub cells: u32,
    pub is_ruled: bool,
}

impl UiListHeading {
    /// A heading with its title over a column as wide as a number of cells, with no line at its left.
    pub fn new(title: &str, cells: u32) -> UiListHeading {
        UiListHeading { title: title.to_string(), cells, is_ruled: false }
    }
}

/// A row: its cells, its light, whether it is the row that adds an item to the list, the name of the item it stands
/// for where its first cell shows the item by a label of its own, such as the groove named none, shown as no groove,
/// the picture at its end, such as a pattern's kind, and the group of rows whose heading it is, its first cell the
/// heading marked open or folded, where it is one, with the mark a person clicks to fold or open it; the heading
/// drawn over it, no place of the cursor's, where it is the first row of a group of a picker's; and the tint it is drawn
/// in, where it takes one.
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
}

/// The tint of a list's row: that of a choice that cannot be taken where the cursor stands.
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
}
