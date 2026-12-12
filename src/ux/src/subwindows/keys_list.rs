// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys list `F1` opens: every key that acts where the person is, each its keys as the tracker shows them beside its title.

use llamatron_strings::text::window::ActionTitle;

use crate::description::legend::KeyLegend;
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
    let legend = KeyLegend::every_key(window);
    let lines: Vec<[String; COLUMNS]> =
        legend.keys.into_iter().map(|key| [key.keys, key.title]).collect();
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
        title: ActionTitle::KEYS_LIST.to_string(),
        look: Box::new(PageDescription::List(list)),
    }
}
