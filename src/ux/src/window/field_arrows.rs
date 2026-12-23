// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where an arrow moves the cursor from a field of a details page, by where the fields stand on the
//! glass: Up and Down first to the next field of the field's own column, of a line of two the one nearest across, and
//! only where the column ends there,
//! across to the band above or below: to the column at the same place in its row where one stands there, a box and its
//! further columns counting as one place and arriving in the box's first column (Drone's OSCILLATORS and TONE,
//! whatever their widths), a box's further columns crossing only up, so that Down and then Up come back; else to its
//! nearest field that overlaps the field across, else
//! to its nearest field (as Up from Transpose reaches the track's Name), never to another column of the field's own
//! band. A group's list, such as a clip's patterns, is its first column, crossed to as any column is: Down arrives on
//! its first row, as from a clip's Name, and Up on its last. Left
//! and Right first to the nearest field on the field's own line, and only where none stands there, to the row nearest
//! it in the column beside it in its band, so that a column shorter than its neighbour is still reached. In a table of
//! fields, Left and Right go along the row to the next field, and Up and Down to the nearest row with a field in the same
//! column; Down from the foot of the columns reaches the table's first field, and Up from its first row the lowest field
//! of the columns. Left and Right go between a list and the column beside it row by row (a clip's first pattern and
//! Pattern order), never along a line of the glass.

use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};

use crate::description::details::{
    UiColumnDescription, UiColumnFrame, UiDetailsDescription, UiFieldTable, UiGroupStyle,
};
use crate::description::list::UiListDescription;
use crate::looks::measures::{
    CELL_GAPS, CELL_GAP_CELLS, COLUMN_GAP_CELLS, CURSOR_MARK_CELLS, HEADER_GAP_CELLS,
    HEADER_INDENT_CELLS, MARKS_CELLS, VALUE_GAP_CELLS,
};

/// The cells a settings page's column takes on the glass beyond its labels and values: the cursor's mark, the marks
/// after a value, the gap to the next column, and the gaps between its grid's cells.
const COLUMN_EDGE_CELLS: u32 =
    CURSOR_MARK_CELLS + MARKS_CELLS + COLUMN_GAP_CELLS + CELL_GAPS * CELL_GAP_CELLS;
/// The cells a header's column takes beyond its labels and values: the space between a label and its value, and the
/// gap to the next column.
const HEADER_EDGE_CELLS: u32 = VALUE_GAP_CELLS + HEADER_GAP_CELLS;

/// Where a group of a style starts across, and the cells each of its columns takes beyond its labels and values.
fn style_cells(style: UiGroupStyle) -> (u32, u32) {
    match style {
        UiGroupStyle::Columns => (0, COLUMN_EDGE_CELLS),
        UiGroupStyle::Header => (HEADER_INDENT_CELLS, HEADER_EDGE_CELLS),
    }
}

/// A field, or a row of a group's list, where it stands on the glass, in character cells: its band, its column in the
/// band, the list first, and its row in the column; its left and right edges; and its line from the top of the tab.
struct UiFieldBox {
    id: Focus,
    band: usize,
    column: usize,
    row: usize,
    left: u32,
    right: u32,
    line: u32,
    /// The place of its column among its band's columns, a box and its further columns counting as one, as Drone's
    /// SWEEP stands second in its row; none for a field of a header's lines.
    place: Option<usize>,
    /// Whether it stands in a box's further column, joined to the box's first, where the box's own rows stand.
    is_joined: bool,
}

impl UiFieldBox {
    /// The field it is; none for a row of a list.
    fn field(&self) -> Option<&FieldId> {
        match &self.id {
            Focus::Field(id) => Some(id),
            _ => None,
        }
    }

    /// Whether it is a field rather than a row of a list, which Left and Right reach only from the column beside it.
    fn is_field(&self) -> bool {
        self.field().is_some()
    }

    /// Whether it stands at another place in its band than a field's own column, which Up and Down cross to only where
    /// no column stands at the same place.
    fn is_at_another_place(&self, other: &UiFieldBox) -> bool {
        other.place.is_some() && self.place != other.place
    }

    fn overlaps_across(&self, other: &UiFieldBox) -> bool {
        self.left < other.right && other.left < self.right
    }

    /// How far its middle stands across from another's, in half cells.
    fn distance_across(&self, other: &UiFieldBox) -> u32 {
        (self.left + self.right).abs_diff(other.left + other.right)
    }
}

/// Every field and list row of the chosen tab where it stands: the bands top to bottom, each as tall as its tallest
/// column and a line between bands, each column's heading a line over its fields, a band's list its first column.
fn field_boxes(details: &UiDetailsDescription) -> Vec<UiFieldBox> {
    let mut boxes = Vec::new();
    let mut top = 0;
    for (band, group) in details.groups.iter().enumerate() {
        let (mut left, edge) = style_cells(group.style);
        let mut height = 0;
        let mut place: Option<usize> = None;
        if let Some(list) = &group.list {
            let width = list_cells(list) + edge;
            boxes.extend(list_boxes(list, band, (left, left + width), top));
            height = list.lines();
            place = Some(0);
            left += width;
        }
        let first_column = usize::from(group.list.is_some());
        for (column, each) in group.columns.iter().enumerate() {
            place = match (group.style, each.frame) {
                (UiGroupStyle::Header, _) => None,
                (UiGroupStyle::Columns, UiColumnFrame::Joined) => place,
                (
                    UiGroupStyle::Columns,
                    UiColumnFrame::Boxed | UiColumnFrame::Unboxed | UiColumnFrame::Items,
                ) => Some(place.map_or(0, |before| before + 1)),
            };
            let width = each.measure.label_cells + each.measure.value_cells + edge;
            let place = UiColumnPlace { band, column: first_column + column, place };
            boxes.extend(column_boxes(each, place, (left, left + width), top));
            height = height.max(each.lines());
            left += width;
        }
        top += height + 1;
    }
    boxes
}

/// The cells a list's columns take across.
fn list_cells(list: &UiListDescription) -> u32 {
    list.headings.iter().map(|heading| heading.cells).sum()
}

/// The rows of a band's list where they stand, its first column, by its left and right edges and the line its band
/// starts on, the rows its box scrolls past standing on under the box's last.
fn list_boxes(
    list: &UiListDescription,
    band: usize,
    (left, right): (u32, u32),
    top: u32,
) -> impl Iterator<Item = UiFieldBox> + '_ {
    let above = top + list.lines_above_rows();
    list.places().into_iter().enumerate().map(move |(row, (_, id))| {
        let line = above + u32::try_from(row).unwrap_or(u32::MAX);
        let (column, place, is_joined) = (0, Some(0), false);
        UiFieldBox { id, band, column, row, left, right, line, place, is_joined }
    })
}

/// Where a column stands: its band, its index among the band's columns, and its place among them, a box and its further
/// columns counting as one, if it has one.
#[derive(Clone, Copy)]
struct UiColumnPlace {
    band: usize,
    column: usize,
    place: Option<usize>,
}

/// The fields of one column where they stand, by where the column stands, its left and right edges, and the line its
/// band starts on: a line's one field across the whole of it, or in a column with lines of two fields where their
/// first stands, and its second to the right of that.
fn column_boxes(
    each: &UiColumnDescription,
    UiColumnPlace { band, column, place }: UiColumnPlace,
    (left, right): (u32, u32),
    top: u32,
) -> impl Iterator<Item = UiFieldBox> + '_ {
    let is_joined = each.frame == UiColumnFrame::Joined;
    let edge_left = left + CURSOR_MARK_CELLS + each.measure.label_cells;
    let first_right = each.measure.pair.map_or(right, |pair| edge_left + pair.first_cells);
    each.fields.iter().enumerate().flat_map(move |(row, first)| {
        let line = top + each.line_of(row);
        first.on_line().enumerate().filter_map(move |(at, field)| {
            let id = Focus::Field(field.id()?.clone());
            let (left, right) = if at == 0 { (left, first_right) } else { (first_right, right) };
            Some(UiFieldBox { id, band, column, row, left, right, line, place, is_joined })
        })
    })
}

/// The field or list row an arrow moves the cursor to from a field or a row of a list; none where nothing lies that
/// way.
pub fn field_toward(details: &UiDetailsDescription, from: &Focus, key: Key) -> Option<Focus> {
    let table = match from {
        Focus::Field(id) => details.table.as_ref().filter(|table| table.has(id)).zip(Some(id)),
        _ => None,
    };
    if let Some((table, id)) = table {
        let above = || (key == Key::Up).then(|| lowest_field(details)).flatten();
        return table_toward(table, id, key).or_else(above).map(Focus::Field);
    }
    let below = || (key == Key::Down).then(|| first_table_field(details)).flatten();
    columns_toward(details, from, key).or_else(|| below().map(Focus::Field))
}

/// The field nearest the foot of the tab's columns, the leftmost of the lowest: where Up from a table's first row goes,
/// and Up from the top of a pattern's drawing.
pub(crate) fn lowest_field(details: &UiDetailsDescription) -> Option<FieldId> {
    let boxes = field_boxes(details);
    let fields = boxes.iter().filter(|each| each.field().is_some());
    let lowest = fields.max_by_key(|each| (each.line, std::cmp::Reverse(each.left)))?;
    lowest.field().cloned()
}

/// The field nearest the top of the tab's columns, the leftmost of the highest: where Home goes on a page with neither
/// sides nor tabs.
pub(crate) fn upper_left_field(details: &UiDetailsDescription) -> Option<FieldId> {
    let boxes = field_boxes(details);
    let fields = boxes.iter().filter(|each| each.field().is_some());
    let first = fields.min_by_key(|each| (each.line, each.left))?;
    first.field().cloned()
}

/// The first field of the tab's table, on its first row that has one: where Down from the foot of the columns goes.
fn first_table_field(details: &UiDetailsDescription) -> Option<FieldId> {
    details.table.as_ref()?.cells().find_map(|cell| cell.id().cloned())
}

/// The field or list row of the tab's columns an arrow moves the cursor to from one of them; none where nothing lies
/// that way.
fn columns_toward(details: &UiDetailsDescription, id: &Focus, key: Key) -> Option<Focus> {
    let boxes = field_boxes(details);
    let from = boxes.iter().find(|each| each.id == *id)?;
    let is_down = key == Key::Down;
    let reached = match key {
        Key::Up | Key::Down => {
            let row = if is_down { from.row.checked_add(1) } else { from.row.checked_sub(1) };
            let in_column = boxes.iter().filter(|each| {
                each.band == from.band && each.column == from.column && Some(each.row) == row
            });
            let nearest = in_column.min_by_key(|each| each.distance_across(from));
            nearest.or_else(|| across_bands(&boxes, from, is_down))
        }
        Key::Left | Key::Right => {
            let is_right = key == Key::Right;
            let on_line = boxes.iter().filter(|each| {
                each.line == from.line
                    && each.is_field()
                    && from.is_field()
                    && if is_right { each.left >= from.right } else { each.right <= from.left }
            });
            let nearest = on_line.min_by_key(|each| each.distance_across(from));
            nearest.or_else(|| beside_in_band(&boxes, from, is_right))
        }
        _ => None,
    };
    reached.map(|each| each.id.clone())
}

/// The field or list row Down or Up crosses to in the bands below or above: its column's first row going down, and its
/// last going up; none from a box's further column going down.
fn across_bands<'a>(
    boxes: &'a [UiFieldBox],
    from: &UiFieldBox,
    is_down: bool,
) -> Option<&'a UiFieldBox> {
    if is_down && from.is_joined {
        return None;
    }
    let is_that_way =
        |each: &&UiFieldBox| if is_down { each.band > from.band } else { each.band < from.band };
    boxes.iter().filter(is_that_way).min_by_key(|each| {
        let is_beside = !each.overlaps_across(from);
        let lines_down = i64::from(each.line) - i64::from(from.line);
        let lines = if is_down { lines_down } else { -lines_down };
        let is_past_its_first = from.place.is_some() && each.is_joined;
        let place = (each.is_at_another_place(from), is_past_its_first);
        (place, is_beside, lines, each.distance_across(from))
    })
}

/// The field or list row in the column beside a place's in its band, on the row nearest its own.
fn beside_in_band<'a>(
    boxes: &'a [UiFieldBox],
    from: &UiFieldBox,
    is_right: bool,
) -> Option<&'a UiFieldBox> {
    let column = if is_right { from.column.checked_add(1) } else { from.column.checked_sub(1) }?;
    let rows: Vec<&UiFieldBox> =
        boxes.iter().filter(|each| each.band == from.band && each.column == column).collect();
    rows.iter().find(|each| each.row == from.row).or_else(|| rows.last()).copied()
}

/// The field of a table an arrow moves the cursor to from a field of it; none at the table's edge that way.
fn table_toward(table: &UiFieldTable, id: &FieldId, key: Key) -> Option<FieldId> {
    let named =
        |row: usize, column: usize| table.rows.get(row)?.cells.get(column)?.as_ref()?.id().cloned();
    let (row, column) = table.rows.iter().enumerate().find_map(|(row, each)| {
        let column =
            (0..each.cells.len()).find(|column| named(row, *column).as_ref() == Some(id))?;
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
