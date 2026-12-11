// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys list `F1` opens: every action that applies where the person is and has a key, in the table's order, its
//! keys as the tracker shows them beside its title.

use llamatron_strings::text::window::MSG_WINDOW_KEYS_LIST;

use crate::actions::{ActionStanding, UserAction};
use crate::description::list::{ListCell, ListDescription, ListHeading, ListRow};
use crate::description::page::PageDescription;
use crate::description::subwindow::SubwindowDescription;
use crate::window::targets::TargetId;
use crate::window::UxWindow;

/// The first of the keys list's targets, past every sample's.
const FIRST_TARGET: u32 = 7000;
/// A row's columns: the keys, and the action's title.
const COLUMNS: usize = 2;

/// The keys list for where the person is.
pub fn keys_list(window: &UxWindow) -> SubwindowDescription {
    let applying = UserAction::all().filter(|action| {
        action.is_reached(window) && action.standing(window) == ActionStanding::Applies
    });
    let lines: Vec<[String; COLUMNS]> = applying
        .filter_map(|action| Some([action.shown_keys()?, action.title.to_string()]))
        .collect();
    let rows = (FIRST_TARGET..).zip(&lines).map(|(target, cells)| ListRow {
        target: TargetId(target),
        cells: cells.iter().map(|text| ListCell { text: text.clone() }).collect(),
        light: None,
        is_new_item: false,
    });
    let widest = |column: usize| lines.iter().map(|cells| cells[column].chars().count()).max();
    let headings = [0, 1].map(|column| ListHeading {
        title: String::new(),
        cells: u32::try_from(widest(column).unwrap_or_default()).unwrap_or(u32::MAX),
    });
    let list = ListDescription {
        headings: headings.to_vec(),
        rows: rows.collect(),
        shown_rows: None,
        cursor: None,
    };
    SubwindowDescription::Open {
        title: MSG_WINDOW_KEYS_LIST.to_string(),
        look: Box::new(PageDescription::List(list)),
    }
}
