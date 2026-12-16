// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mod Matrix tab as a table, as the text UI draws it: a heading over each column, as wide as the widest value it can
//! show; a row for each lane under its number, its route's settings in its cells; under a lane whose Source or Via reads
//! a MIDI CC, a row holding each CC's number under its Source or its Via; and what the cursor's lane does, said under the
//! table. Each cell is a field, named by its column's heading and its own full label, such as "Slot 2 source".

use llamatron_session::document::matrix_columns::{matrix_columns, matrix_lanes};
use llamatron_session::document::sound_tabs::{SoundPage, SoundRow};
use llamatron_session::document::Document;

use crate::description::list::UiListHeading;
use crate::looks::details::{UiShownTable, UiShownTableRow};
use crate::looks::sound_page::setting_row;

/// The width of a text in character cells.
fn cells(text: &str) -> u32 {
    u32::try_from(text.chars().count()).unwrap_or(u32::MAX)
}

/// The Mod Matrix of a sound's page as a table.
pub fn matrix_table(document: &Document, page: &SoundPage) -> UiShownTable {
    let setlist = document.setlist();
    let columns: Vec<UiListHeading> = matrix_columns()
        .iter()
        .map(|column| {
            let widest = (column.values)(setlist).iter().map(|value| cells(value)).max();
            let width = cells(column.heading).max(widest.unwrap_or(0));
            UiListHeading { title: column.heading.to_string(), cells: width }
        })
        .collect();
    let mut rows = Vec::new();
    for lane in matrix_lanes(document, page.owner(), page.sound()) {
        for (place, settings) in lane.rows.iter().enumerate() {
            let label = if place == 0 { lane.label.clone() } else { String::new() };
            let cell = |setting: &Option<_>| {
                let row = SoundRow::Route { number: lane.number, setting: (*setting)? };
                setting_row(document, page, row, |labels| labels.full)
            };
            let cells = settings.iter().map(cell).collect();
            rows.push(UiShownTableRow { label, cells, remark: Some(lane.remark.clone()) });
        }
    }
    let label_cells = rows.iter().map(|row| cells(&row.label)).max().unwrap_or(0);
    UiShownTable { columns, label_cells, rows }
}
