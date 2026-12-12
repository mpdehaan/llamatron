// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where an arrow moves the cursor from a field of a details page, by where the fields stand on the glass (the user,
//! 2026-12-12): Up and Down first to the next field of the field's own column, and only where the column ends there,
//! across to the band above or below: to its nearest field that overlaps the field across, else to its nearest field
//! (as Up from Transpose reaches the track's Name), never to another column of the field's own band; Left
//! and Right first to the nearest field on the field's own line, and only where none stands there, to the row nearest
//! it in the column beside it in its band, so that a column shorter than its neighbour is still reached.

use crate::description::details::{ColumnDescription, DetailsDescription};
use crate::keys::constants::{DOWN, LEFT, RIGHT, UP};
use crate::window::cursor_place::FieldName;

/// The cells a column takes on the glass beyond its labels and values: the cursor's mark, the marks after a value and
/// the gap to the next column (the glass's --glass-column-gap of four cells, and two cells of marks each side).
const COLUMN_EDGE_CELLS: u32 = 8;

/// A field where it stands on the glass, in character cells: its band, its column in the band and its row in the
/// column; its left and right edges; and its line from the top of the tab.
struct FieldBox {
    name: FieldName,
    band: usize,
    column: usize,
    row: usize,
    left: u32,
    right: u32,
    line: u32,
}

impl FieldBox {
    fn overlaps_across(&self, other: &FieldBox) -> bool {
        self.left < other.right && other.left < self.right
    }

    /// How far its middle stands across from another's, in half cells.
    fn distance_across(&self, other: &FieldBox) -> u32 {
        (self.left + self.right).abs_diff(other.left + other.right)
    }
}

/// Every field of the chosen tab where it stands: the bands top to bottom, each as tall as its tallest column and a
/// line between bands, each column's heading a line over its fields.
fn field_boxes(details: &DetailsDescription) -> Vec<FieldBox> {
    let mut boxes = Vec::new();
    let mut top = 0;
    for (band, group) in details.groups.iter().enumerate() {
        let mut left = 0;
        let mut height = 0;
        for (column, each) in group.columns.iter().enumerate() {
            let heading = u32::from(each.heading.is_some());
            let width = each.measure.label_cells + each.measure.value_cells + COLUMN_EDGE_CELLS;
            for (row, field) in each.fields.iter().enumerate() {
                let line = top + heading + u32::try_from(row).unwrap_or(u32::MAX);
                let name = each.name_of(field);
                boxes.push(FieldBox { name, band, column, row, left, right: left + width, line });
            }
            height = height.max(heading + u32::try_from(each.fields.len()).unwrap_or(u32::MAX));
            left += width;
        }
        top += height + 1;
    }
    boxes
}

/// The field an arrow moves the cursor to from a named field; none where no field lies that way.
pub fn field_toward(
    details: &DetailsDescription,
    name: &FieldName,
    key: &str,
) -> Option<FieldName> {
    let boxes = field_boxes(details);
    let from = boxes.iter().find(|each| each.name == *name)?;
    let is_down = key == DOWN;
    let reached = match key {
        UP | DOWN => {
            let row = if is_down { from.row.checked_add(1) } else { from.row.checked_sub(1) };
            let in_column = boxes.iter().find(|each| {
                each.band == from.band && each.column == from.column && Some(each.row) == row
            });
            let is_that_way = |each: &&FieldBox| {
                if is_down {
                    each.band > from.band
                } else {
                    each.band < from.band
                }
            };
            let nearest = || {
                let that_way = boxes.iter().filter(is_that_way);
                that_way.min_by_key(|each| {
                    let is_beside = !each.overlaps_across(from);
                    (is_beside, each.line.abs_diff(from.line), each.distance_across(from))
                })
            };
            in_column.or_else(nearest)
        }
        LEFT | RIGHT => {
            let is_right = key == RIGHT;
            let on_line = boxes.iter().filter(|each| {
                each.line == from.line
                    && if is_right { each.left >= from.right } else { each.right <= from.left }
            });
            let nearest = on_line.min_by_key(|each| each.distance_across(from));
            return nearest
                .map(|each| each.name.clone())
                .or_else(|| beside_in_band(details, from, is_right));
        }
        _ => None,
    };
    reached.map(|each| each.name.clone())
}

/// The field in the column beside a field's in its band, on the row nearest its own.
fn beside_in_band(
    details: &DetailsDescription,
    from: &FieldBox,
    is_right: bool,
) -> Option<FieldName> {
    let columns = &details.groups.get(from.band)?.columns;
    let column = if is_right { from.column.checked_add(1) } else { from.column.checked_sub(1) };
    let beside: &ColumnDescription = columns.get(column?)?;
    let nearest = beside.fields.get(from.row).or_else(|| beside.fields.last())?;
    Some(beside.name_of(nearest))
}
