// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The measures of a column's parts on the glass in character cells, stated once: the window measures columns and
//! places fields by them, and the page's style sheet takes them as tokens written from here by the test that writes the
//! page's types.

/// The gap between a column's grid's cells, of which a column's four have three.
pub const CELL_GAP_CELLS: u32 = 1;
pub const CELL_GAPS: u32 = 3;
/// The gap between two columns.
pub const COLUMN_GAP_CELLS: u32 = 4;
/// The cursor's mark before a field's label.
pub const CURSOR_MARK_CELLS: u32 = 1;
/// Beside a value: the marks of a value from above, a lock and a picker.
pub const MARKS_CELLS: u32 = 6;
/// Between a column's widest label and its values, beyond the grid's gap, so that the values read apart from the labels.
pub const LABEL_VALUE_GAP_CELLS: u32 = 5;
/// Between a value and where it comes from, between a gauge's segments and its value, and in a header between a label
/// and its value.
pub const VALUE_GAP_CELLS: u32 = 1;
/// On a line of two fields, after each value: a gap, the mark of its picker and a gap; and the room of the second value,
/// a longer one cut with "…".
pub const PAIR_MARK_CELLS: u32 = 3;
pub const PAIR_SECOND_CELLS: u32 = 20;

/// The text UI's header over a pattern's drawing: its indent from the drawing's left, and the gap between its columns.
pub const HEADER_INDENT_CELLS: u32 = 2;
pub const HEADER_GAP_CELLS: u32 = 3;
/// A toggle's square, a character and a half wide, large enough to click and to see its mark, in half cells.
pub const TOGGLE_HALF_CELLS: u32 = 3;
pub const HALVES_A_CELL: u32 = 2;
/// The segments a gauge is drawn in, a cell each: few enough for the eye to read.
pub const GAUGE_SEGMENTS: u32 = 10;

/// The cells a toggle's square takes, in whole cells.
pub const fn toggle_cells() -> u32 {
    TOGGLE_HALF_CELLS.div_ceil(HALVES_A_CELL)
}
