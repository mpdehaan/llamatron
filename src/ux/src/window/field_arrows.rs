// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where an arrow moves the cursor from a field of a details page, by where the fields stand on the glass (the user,
//! 2026-12-12): Up and Down first to the next field of the field's own column, and only where the column ends there,
//! across to the band above or below: to its nearest field that overlaps the field across, else to its nearest field
//! (as Up from Transpose reaches the track's Name), never to another column of the field's own band; Left
//! and Right first to the nearest field on the field's own line, and only where none stands there, to the row nearest
//! it in the column beside it in its band, so that a column shorter than its neighbour is still reached. In a table of
//! fields, Left and Right go along the row to the next field, and Up and Down to the nearest row with a field in the same
//! column.

use llamatron_session::input::key::Key;

use crate::description::details::{UiColumnDescription, UiDetailsDescription, UiFieldTable};
use crate::window::constants::CELLS_UNIT;
use crate::window::cursor_place::UiFieldName;

/// The glass's style sheet of measures, where a column's widths on the glass are defined.
const GLASS_TOKENS: &str = include_str!("../../tauri/web/styles/tokens.css");
/// The tokens of what a column takes on the glass beyond its labels and values: the cursor's mark, the marks after a
/// value and the gap to the next column; and the gap between its grid's cells, of which a column's four have three.
const COLUMN_EDGE_TOKENS: [&str; 3] =
    ["--cursor-mark-width", "--marks-width", "--glass-column-gap"];
const CELL_GAP_TOKEN: &str = "--glass-cell-gap";
const CELL_GAPS: u32 = 3;
/// What ends a token's value.
const TOKEN_END: char = ';';

/// A token's measure in character cells, read from the glass's style sheet; none where it is no measure in cells.
fn token_cells(token: &str) -> u32 {
    let value = GLASS_TOKENS.split_once(&format!("{token}:")).map(|(_, after)| after);
    let measure = value.and_then(|after| after.split(TOKEN_END).next()).unwrap_or_default();
    measure.trim().trim_end_matches(CELLS_UNIT).parse().unwrap_or_default()
}

/// The cells a column takes on the glass beyond its labels and values.
fn column_edge_cells() -> u32 {
    let edges: u32 = COLUMN_EDGE_TOKENS.iter().map(|token| token_cells(token)).sum();
    edges + CELL_GAPS * token_cells(CELL_GAP_TOKEN)
}

/// A field where it stands on the glass, in character cells: its band, its column in the band and its row in the
/// column; its left and right edges; and its line from the top of the tab.
struct UiFieldBox {
    name: UiFieldName,
    band: usize,
    column: usize,
    row: usize,
    left: u32,
    right: u32,
    line: u32,
}

impl UiFieldBox {
    fn overlaps_across(&self, other: &UiFieldBox) -> bool {
        self.left < other.right && other.left < self.right
    }

    /// How far its middle stands across from another's, in half cells.
    fn distance_across(&self, other: &UiFieldBox) -> u32 {
        (self.left + self.right).abs_diff(other.left + other.right)
    }
}

/// Every field of the chosen tab where it stands: the bands top to bottom, each as tall as its tallest column and a
/// line between bands, each column's heading a line over its fields.
fn field_boxes(details: &UiDetailsDescription) -> Vec<UiFieldBox> {
    let mut boxes = Vec::new();
    let mut top = 0;
    let edge_cells = column_edge_cells();
    for (band, group) in details.groups.iter().enumerate() {
        let mut left = 0;
        let mut height = 0;
        for (column, each) in group.columns.iter().enumerate() {
            let width = each.measure.label_cells + each.measure.value_cells + edge_cells;
            for (row, field) in each.fields.iter().enumerate() {
                let line = top + each.line_of(row);
                let name = each.name_of(field);
                boxes.push(UiFieldBox { name, band, column, row, left, right: left + width, line });
            }
            height = height.max(each.lines());
            left += width;
        }
        top += height + 1;
    }
    boxes
}

/// The field an arrow moves the cursor to from a named field; none where no field lies that way.
pub fn field_toward(
    details: &UiDetailsDescription,
    name: &UiFieldName,
    key: Key,
) -> Option<UiFieldName> {
    if let Some(table) = details.table.as_ref().filter(|table| table.has(name)) {
        return table_toward(table, name, key);
    }
    let boxes = field_boxes(details);
    let from = boxes.iter().find(|each| each.name == *name)?;
    let is_down = key == Key::Down;
    let reached = match key {
        Key::Up | Key::Down => {
            let row = if is_down { from.row.checked_add(1) } else { from.row.checked_sub(1) };
            let in_column = boxes.iter().find(|each| {
                each.band == from.band && each.column == from.column && Some(each.row) == row
            });
            let is_that_way = |each: &&UiFieldBox| {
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
        Key::Left | Key::Right => {
            let is_right = key == Key::Right;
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
    details: &UiDetailsDescription,
    from: &UiFieldBox,
    is_right: bool,
) -> Option<UiFieldName> {
    let columns = &details.groups.get(from.band)?.columns;
    let column = if is_right { from.column.checked_add(1) } else { from.column.checked_sub(1) };
    let beside: &UiColumnDescription = columns.get(column?)?;
    let nearest = beside.fields.get(from.row).or_else(|| beside.fields.last())?;
    Some(beside.name_of(nearest))
}

/// The field of a table an arrow moves the cursor to from a named field of it; none at the table's edge that way.
fn table_toward(table: &UiFieldTable, name: &UiFieldName, key: Key) -> Option<UiFieldName> {
    let heading = |column: usize| table.columns.get(column).map(|each| each.title.clone());
    let named = |row: usize, column: usize| {
        let field = table.rows.get(row)?.cells.get(column)?.as_ref()?;
        Some(UiFieldName { heading: heading(column), label: field.label.clone() })
    };
    let (row, column) = table.rows.iter().enumerate().find_map(|(row, each)| {
        let column =
            (0..each.cells.len()).find(|column| named(row, *column).as_ref() == Some(name))?;
        Some((row, column))
    })?;
    match key {
        Key::Up => (0..row).rev().find_map(|above| named(above, column)),
        Key::Down => (row + 1..table.rows.len()).find_map(|below| named(below, column)),
        Key::Left => (0..column).rev().find_map(|before| named(row, before)),
        Key::Right => (column + 1..table.columns.len()).find_map(|after| named(row, after)),
        _ => None,
    }
}
