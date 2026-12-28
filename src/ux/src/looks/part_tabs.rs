// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The panel of a part of a page that has several tabs: the line of the part's rows that every tab shows, then the names
//! of its tabs over the columns of the one shown, placed as its layout places them, so that a change of a value moves
//! no name, no column and no row.

use llamatron_document::Document;
use llamatron_model::pages::page_tab::{PageColumn, PageTab};

use crate::description::details::{
    UiColumnDescription, UiColumnFrame, UiColumnGroupDescription, UiTabLabel, UiTabRow,
};
use crate::looks::details::{every_field, row_fields, tiled_column_of, UiDetailsNumbers};

/// The groups of the tab shown of a part that has several, by the names of the page's tabs: the line over the names, and
/// its columns under them.
pub(super) fn part_tab_groups(
    tab: &PageTab,
    labels: &[UiTabLabel],
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> (Vec<UiColumnGroupDescription>, Vec<UiColumnGroupDescription>) {
    let over = row_fields(&tab.top, document, numbers);
    let alone = |field| tiled_column_of(None, vec![field], UiColumnFrame::Unboxed);
    let line = UiColumnGroupDescription::new(over.into_iter().map(alone).collect());
    let columns = tab.columns.iter().map(|column| part_column(column, document, numbers)).collect();
    let part_tabs = Some(names_of_part(tab, labels));
    let under = UiColumnGroupDescription { part_tabs, ..UiColumnGroupDescription::new(columns) };
    (vec![line], vec![under])
}

/// The names of the tabs of a tab's part, each the same place as the tab of the page that it is.
fn names_of_part(tab: &PageTab, labels: &[UiTabLabel]) -> UiTabRow {
    let part = tab.name.with_index_in_part(0);
    let is_of_part =
        |label: &&UiTabLabel| label.name.is_some_and(|name| name.with_index_in_part(0) == part);
    let name = |label: &UiTabLabel| UiTabLabel {
        icon: None,
        tile: None,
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
    let fields = row_fields(&column.rows, document, numbers);
    let shown = tiled_column_of(Some(&column.heading), fields, frame);
    UiColumnDescription { measure: widest.measure, ..shown }
}
