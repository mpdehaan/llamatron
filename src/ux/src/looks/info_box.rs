// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How wide the box of a tab's info text is, where the tab has no rows for the text to be under: as wide as the boxes
//! under it.

use crate::description::details::{
    UiColumnDescription, UiColumnGroupDescription, UiColumnMeasure, UiInfoText,
};
use crate::description::list::UiListDescription;
use crate::looks::measures::{
    BOX_PADDINGS_CELLS, COLUMN_GAP_CELLS, LABEL_GAP_CELLS, LEAST_INFO_CELLS, LIST_MARK_CELLS,
};

/// The cells a box of settings takes across beyond its labels and values, but its outline.
const BOX_EDGE_CELLS: u32 = LABEL_GAP_CELLS + BOX_PADDINGS_CELLS;

/// Makes a box that has an info text alone as wide as the widest of the rows of boxes under it, and a row narrower than
/// an info text needs as wide as that.
pub(super) fn fit_info_box(
    above: &mut [UiColumnGroupDescription],
    under: &mut [UiColumnGroupDescription],
) {
    let mut columns = above.iter_mut().flat_map(|group| &mut group.columns);
    let is_info_alone =
        |column: &&mut UiColumnDescription| column.info.is_some() && column.fields.is_empty();
    let Some(column) = columns.find(is_info_alone) else { return };
    let Some(widest) = under.iter_mut().max_by_key(|group| row_cells(group)) else { return };
    widen_row(widest, (LEAST_INFO_CELLS + BOX_EDGE_CELLS).saturating_sub(row_cells(widest)));
    let value_cells = row_cells(widest) - BOX_EDGE_CELLS;
    column.measure = UiColumnMeasure { value_cells, ..column.measure };
    let spanned_boxes = box_count(widest);
    column.info = column.info.take().map(|info| UiInfoText { spanned_boxes, ..info });
}

/// How many boxes a row has, its list among them.
fn box_count(group: &UiColumnGroupDescription) -> u32 {
    let boxes = group.columns.len() + usize::from(group.list.is_some());
    u32::try_from(boxes).unwrap_or(u32::MAX)
}

/// The cells a row of boxes takes across, the gaps between them included, but their outlines.
fn row_cells(group: &UiColumnGroupDescription) -> u32 {
    let list = group.list.as_ref().map_or(0, list_cells);
    let columns: u32 = group.columns.iter().map(column_cells).sum();
    list + columns + COLUMN_GAP_CELLS * box_count(group).saturating_sub(1)
}

fn column_cells(column: &UiColumnDescription) -> u32 {
    column.measure.label_cells + column.measure.value_cells + BOX_EDGE_CELLS
}

fn list_cells(list: &UiListDescription) -> u32 {
    LIST_MARK_CELLS + list.headings.iter().map(|heading| heading.cells).sum::<u32>()
}

/// Makes a row of boxes wider by so many cells, the room added to its first box's values or to its list's names.
fn widen_row(group: &mut UiColumnGroupDescription, by: u32) {
    let of_list = group.list.as_mut().and_then(|list| list.headings.first_mut());
    if let Some(heading) = of_list {
        heading.cells += by;
    } else if let Some(column) = group.columns.first_mut() {
        column.measure.value_cells += by;
    }
}
