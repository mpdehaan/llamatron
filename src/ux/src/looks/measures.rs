// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The measures of a column's parts on the glass in character cells, stated once: the window measures columns and
//! places fields by them, and the page's style sheet takes them as tokens written from here by the test that writes the
//! page's types.

/// The room inside a box of settings beside its rows' text, both sides together, and between a label and its value.
pub const BOX_PADDINGS_CELLS: u32 = 3;
pub const LABEL_GAP_CELLS: u32 = 2;
/// The gap between two boxes of settings.
pub const COLUMN_GAP_CELLS: u32 = 2;
/// The least room the labels and values of a box of settings take together, so that a tab's short boxes are one width.
pub const LEAST_BOX_CELLS: u32 = 29;
/// The least room the labels and values of a box with a tab's info text take together, so that every such text is on one
/// line where the glass has the room.
pub const LEAST_INFO_CELLS: u32 = 58;
/// Before the names of a list: the cursor's mark, and the gap after it.
pub const LIST_MARK_CELLS: u32 = 3;
/// After a value, inside its room: the gap before its marks, and the marks of a value from above, a lock and a picker,
/// each kind in one place down a box.
pub const MARKS_CELLS: u32 = 5;
/// After a value whose only mark is its picker's: the gap before the mark, and the mark.
pub const PICKER_MARK_CELLS: u32 = 3;
/// Between a value and where it comes from, between a gauge's segments and its value, and in a header between a label
/// and its value.
pub const VALUE_GAP_CELLS: u32 = 1;
/// On a line of two fields, after each value: a gap, the mark of its picker and a gap; and the room of the second value,
/// a longer one cut with "…".
pub const PAIR_MARK_CELLS: u32 = 3;
pub const PAIR_SECOND_CELLS: u32 = 20;
/// Beside the word of a button that is after a value: the gap before the button, and its room at both sides of the word.
pub const BUTTON_EDGE_CELLS: u32 = 5;

/// The text UI's header over a pattern's drawing: its indent from the drawing's left, and the gap between its columns.
pub const HEADER_INDENT_CELLS: u32 = 2;
pub const HEADER_GAP_CELLS: u32 = 3;
/// A toggle's square, large enough to click and to see its mark.
pub const TOGGLE_CELLS: u32 = 2;
/// The segments a gauge is drawn in, and the cells they take together.
pub const GAUGE_SEGMENTS: u32 = 20;
pub const GAUGE_CELLS: u32 = 15;
/// The cells that a gauge takes in the panel under a page's tiles, beside the pictures of what it moves.
pub const PANEL_GAUGE_CELLS: u32 = 9;
