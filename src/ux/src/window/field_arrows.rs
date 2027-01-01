// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where an arrow moves the cursor from a field of a details page, by where the fields are on the glass: Up and Down
//! first to the next field of the field's own column, and only where the column ends there, across to the band above or
//! below: to the column at the same place in its row where there is one (Drone's OSCILLATORS and TONE, whatever their
//! widths); else to its nearest field that overlaps the field across, else to its nearest field (as Up from Accent
//! reaches the track's Name), never to another column of the field's own band. Left and Right first to the nearest field
//! on the field's own line, and only where there is none, to the row nearest it in the column beside it in its band, so
//! that a column shorter than its neighbour is still reached. In a table of fields, Left and Right go along the row to
//! the next field, and Up and Down to the nearest row with a field in the same column; Down from the foot of the columns
//! reaches the table's first field, and Up from its first row the lowest field of the columns.

use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::FieldId;

use crate::description::details::{
    UiColumnDescription, UiColumnGroupDescription, UiDetailsDescription, UiFieldTable, UiGroupStyle,
};
use crate::looks::measures::{
    BOX_PADDINGS_CELLS, COLUMN_GAP_CELLS, HEADER_FIELD_EDGE_CELLS, HEADER_GAP_CELLS,
    HEADER_INDENT_CELLS, LABEL_GAP_CELLS,
};

/// The cells a box of settings takes on the glass beyond its labels and values: the room inside it, the gap between a
/// label and its value, and the gap to the next box.
const COLUMN_EDGE_CELLS: u32 = BOX_PADDINGS_CELLS + LABEL_GAP_CELLS + COLUMN_GAP_CELLS;
/// The cells a header's column takes beyond its labels and values, with the gap to the next column.
const HEADER_EDGE_CELLS: u32 = HEADER_FIELD_EDGE_CELLS + HEADER_GAP_CELLS;

/// Where a group of a style starts across, and the cells each of its columns takes beyond its labels and values.
fn style_cells(style: UiGroupStyle) -> (u32, u32) {
    match style {
        UiGroupStyle::Columns | UiGroupStyle::Halves | UiGroupStyle::Whole => {
            (0, COLUMN_EDGE_CELLS)
        }
        UiGroupStyle::Header => (HEADER_INDENT_CELLS, HEADER_EDGE_CELLS),
    }
}

/// `left`, `right` and `line` are in character cells from the top left of the tab.
struct UiFieldBox {
    id: FieldId,
    band: usize,
    column: usize,
    row: usize,
    left: u32,
    right: u32,
    line: u32,
    /// The place of its column's box among its band's; none for a field of a header's lines.
    place: Option<usize>,
}

impl UiFieldBox {
    /// Up and Down cross to such a field only where no column is at the same place.
    fn is_at_another_place(&self, other: &UiFieldBox) -> bool {
        other.place.is_some() && self.place != other.place
    }

    fn overlaps_across(&self, other: &UiFieldBox) -> bool {
        self.left < other.right && other.left < self.right
    }

    /// In half cells, from middle to middle.
    fn distance_across(&self, other: &UiFieldBox) -> u32 {
        (self.left + self.right).abs_diff(other.left + other.right)
    }
}

/// The bands top to bottom, each as tall as its tallest box, with a line between bands.
fn field_boxes(details: &UiDetailsDescription) -> Vec<UiFieldBox> {
    let mut boxes = Vec::new();
    let mut top = 0;
    for (band, group) in details.groups.iter().enumerate() {
        boxes.extend(band_boxes(group, band, top));
        top += group.columns.iter().map(UiColumnDescription::lines).max().unwrap_or(0) + 1;
    }
    boxes
}

fn band_boxes(group: &UiColumnGroupDescription, band: usize, top: u32) -> Vec<UiFieldBox> {
    let (mut left, edge) = style_cells(group.style);
    let has_places = group.style != UiGroupStyle::Header;
    let mut boxes = Vec::new();
    for (column, each) in group.columns.iter().enumerate() {
        let right = left + each.measure.label_cells + each.measure.value_cells + edge;
        let of_column = UiColumnPlace { band, column, place: has_places.then_some(column) };
        boxes.extend(column_boxes(each, of_column, (left, right), top));
        left = right;
    }
    boxes
}

/// Where a column is: its band, its index among the band's columns, and the place of its box among the band's, where it
/// has one.
#[derive(Clone, Copy)]
struct UiColumnPlace {
    band: usize,
    column: usize,
    place: Option<usize>,
}

/// The rows count only the fields that the cursor goes to, so that Up and Down pass over those that a switch turns off.
/// A switch is on the line of the heading.
fn column_boxes(
    each: &UiColumnDescription,
    UiColumnPlace { band, column, place }: UiColumnPlace,
    (left, right): (u32, u32),
    top: u32,
) -> impl Iterator<Item = UiFieldBox> + '_ {
    let switch = each.switch.iter().map(|switch| (switch, 0));
    let fields = each.fields.iter().enumerate().map(|(row, field)| (field, each.line_of(row)));
    let reached = switch.chain(fields).filter(|(field, _)| field.place().is_some());
    let reached = reached.filter_map(|(field, line)| Some((field.id()?.clone(), line)));
    reached.enumerate().map(move |(row, (id, line))| UiFieldBox {
        id,
        band,
        column,
        row,
        left,
        right,
        line: top + line,
        place,
    })
}

/// None where nothing lies that way.
pub fn field_toward(details: &UiDetailsDescription, from: &FieldId, key: Key) -> Option<FieldId> {
    if let Some(table) = details.table.as_ref().filter(|table| table.has(from)) {
        let above = || (key == Key::Up).then(|| lowest_field(details)).flatten();
        return table_toward(table, from, key).or_else(above);
    }
    let below = || (key == Key::Down).then(|| first_table_field(details)).flatten();
    columns_toward(details, from, key).or_else(below)
}

/// The leftmost of the lowest: where Up from a table's first row goes, and Up from the top of a pattern's drawing.
pub(crate) fn lowest_field(details: &UiDetailsDescription) -> Option<FieldId> {
    let lowest = |each: &UiFieldBox| (each.line, std::cmp::Reverse(each.left));
    Some(field_boxes(details).into_iter().max_by_key(lowest)?.id)
}

/// The leftmost of the highest: where Home goes on a page with neither sides nor tabs.
pub(crate) fn upper_left_field(details: &UiDetailsDescription) -> Option<FieldId> {
    Some(field_boxes(details).into_iter().min_by_key(|each| (each.line, each.left))?.id)
}

/// Where Down from the foot of the columns goes.
fn first_table_field(details: &UiDetailsDescription) -> Option<FieldId> {
    details.table.as_ref()?.cells().find_map(|cell| cell.id().cloned())
}

fn columns_toward(details: &UiDetailsDescription, id: &FieldId, key: Key) -> Option<FieldId> {
    let boxes = field_boxes(details);
    let from = boxes.iter().find(|each| each.id == *id)?;
    let is_down = key == Key::Down;
    let reached = match key {
        Key::Up | Key::Down => {
            let row = if is_down { from.row.checked_add(1) } else { from.row.checked_sub(1) };
            let mut in_column = boxes.iter().filter(|each| {
                each.band == from.band && each.column == from.column && Some(each.row) == row
            });
            in_column.next().or_else(|| across_bands(&boxes, from, is_down))
        }
        Key::Left | Key::Right => {
            let is_right = key == Key::Right;
            let on_line = boxes.iter().filter(|each| {
                let is_that_way =
                    if is_right { each.left >= from.right } else { each.right <= from.left };
                each.line == from.line && is_that_way
            });
            let nearest = on_line.min_by_key(|each| each.distance_across(from));
            nearest.or_else(|| beside_in_band(&boxes, from, is_right))
        }
        _ => None,
    };
    reached.map(|each| each.id.clone())
}

fn across_bands<'a>(
    boxes: &'a [UiFieldBox],
    from: &UiFieldBox,
    is_down: bool,
) -> Option<&'a UiFieldBox> {
    let is_that_way =
        |each: &&UiFieldBox| if is_down { each.band > from.band } else { each.band < from.band };
    boxes.iter().filter(is_that_way).min_by_key(|each| {
        let is_beside = !each.overlaps_across(from);
        let lines_down = i64::from(each.line) - i64::from(from.line);
        let lines = if is_down { lines_down } else { -lines_down };
        (each.is_at_another_place(from), is_beside, lines, each.distance_across(from))
    })
}

fn beside_in_band<'a>(
    boxes: &'a [UiFieldBox],
    from: &UiFieldBox,
    is_right: bool,
) -> Option<&'a UiFieldBox> {
    let is_beside = |each: &&UiFieldBox| {
        let is_that_way =
            if is_right { each.column > from.column } else { each.column < from.column };
        each.band == from.band && is_that_way
    };
    let beside = boxes.iter().filter(is_beside);
    beside.min_by_key(|each| (each.column.abs_diff(from.column), each.row.abs_diff(from.row)))
}

/// None at the table's edge that way. Up and Down go to the cell in the same column, or to the nearest at its left where
/// the row has none there.
fn table_toward(table: &UiFieldTable, id: &FieldId, key: Key) -> Option<FieldId> {
    let named =
        |row: usize, column: usize| table.rows.get(row)?.cells.get(column)?.as_ref()?.id().cloned();
    let (row, column) = table.rows.iter().enumerate().find_map(|(row, each)| {
        let column =
            (0..each.cells.len()).find(|column| named(row, *column).as_ref() == Some(id))?;
        Some((row, column))
    })?;
    let in_row = |row: usize| (0..=column).rev().find_map(|at| named(row, at));
    match key {
        Key::Up => in_row(row.checked_sub(1)?),
        Key::Down => in_row(row + 1),
        Key::Left => (0..column).rev().find_map(|before| named(row, before)),
        Key::Right => (column + 1..table.columns.len()).find_map(|after| named(row, after)),
        _ => None,
    }
}
