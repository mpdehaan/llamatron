// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The panel of a part of a page that has several tabs: the names of its tabs; and the line of the part's rows that every
//! tab shows over the columns of the one shown, placed as its layout places them, so that a change of a value moves no
//! name, no column and no row.

use llamatron_document::Document;
use llamatron_model::pages::page_tab::{PageColumn, PageTab};

use crate::description::details::{
    UiColumnDescription, UiColumnFrame, UiColumnGroupDescription, UiTabLabel, UiTabRow,
};
use crate::looks::details::{
    every_field, heading_switch, row_fields, tiled_column_of, UiDetailsNumbers,
};

/// The groups of the tab shown of a part that has several: the line of the part's rows that every tab shows, where any
/// of them shows, and its columns under it.
pub(super) fn part_tab_groups(
    tab: &PageTab,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> (Vec<UiColumnGroupDescription>, Vec<UiColumnGroupDescription>) {
    let over = row_fields(&tab.top, document, numbers);
    let alone = |field| tiled_column_of(None, vec![field], UiColumnFrame::Unboxed);
    let line: Vec<UiColumnDescription> = over.into_iter().map(alone).collect();
    let line = (!line.is_empty()).then(|| UiColumnGroupDescription::new(line));
    let columns = tab.columns.iter().map(|column| part_column(column, document, numbers)).collect();
    (line.into_iter().collect(), vec![UiColumnGroupDescription::new(columns)])
}

/// The names of the tabs of a tab's part, each the same place as the tab of the page that it is.
pub(super) fn names_of_part(tab: &PageTab, labels: &[UiTabLabel]) -> UiTabRow {
    let part = tab.name.with_index_in_part(0);
    let is_of_part =
        |label: &&UiTabLabel| label.name.is_some_and(|name| name.with_index_in_part(0) == part);
    let name = |label: &UiTabLabel| UiTabLabel {
        icon: None,
        tile: None,
        type_field: None,
        is_group_start: false,
        ..label.clone()
    };
    UiTabRow::new(labels.iter().filter(is_of_part).map(name).collect())
}

/// A column with its fields that show, under its heading also where none shows, as wide as every field that it can show
/// needs.
fn part_column(
    column: &PageColumn,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> UiColumnDescription {
    let frame = UiColumnFrame::Unboxed;
    let widest = tiled_column_of(None, every_field(&column.rows, document), frame);
    let switch = heading_switch(column, document, numbers);
    let fields = row_fields(&column.rows, document, numbers);
    let shown = tiled_column_of(column.heading.as_deref(), fields, frame);
    UiColumnDescription { switch, measure: widest.measure, ..shown }
}
