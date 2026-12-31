// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The measures of a column's parts on the glass in character cells, stated once: the window measures columns and
//! places fields by them, and the page's style sheet takes them as tokens written from here by the test that writes the
//! page's types.

/// The room inside a box of settings beside its rows' text, both sides together, and between the room of the longest label
/// and the values. That label is about a cell narrower than its count of cells, so that the values start about four cells
/// after it.
pub const BOX_PADDINGS_CELLS: u32 = 3;
pub const LABEL_GAP_CELLS: u32 = 3;
/// The gap between two boxes of settings.
pub const COLUMN_GAP_CELLS: u32 = 2;
/// The least room the labels and values of a box of settings take together, so that a tab's short boxes are one width.
pub const LEAST_BOX_CELLS: u32 = 29;
/// After a value, inside its room: the gap before its marks, and the marks of a value from above, a lock and a picker,
/// each kind in one place down a box.
pub const MARKS_CELLS: u32 = 5;
/// After a value whose only mark is its picker's: the gap before the mark, and the mark.
pub const PICKER_MARK_CELLS: u32 = 3;
/// Between a value and where it comes from, and between a gauge's segments and its value.
pub const VALUE_GAP_CELLS: u32 = 1;

/// Fields side by side in a line, such as those over a pattern's drawing: how far the first label is from the drawing's
/// left; the gap between a label and its value, the room at the two sides of a field together and the gap between two
/// fields, small enough that all of a pattern's fields are on one line of a large window; and what a field takes beyond
/// its label and its value.
pub const HEADER_INDENT_CELLS: u32 = 2;
pub const HEADER_LABEL_GAP_CELLS: u32 = 1;
pub const HEADER_PADDINGS_CELLS: u32 = 1;
pub const HEADER_GAP_CELLS: u32 = 2;
pub const HEADER_FIELD_EDGE_CELLS: u32 = HEADER_LABEL_GAP_CELLS + HEADER_PADDINGS_CELLS;
/// The room of a button in such a line around its word, beyond what any field takes: its icon and its sides.
pub const BUTTON_EDGE_CELLS: u32 = 4;
/// The room of a toggle switch, which the page's style sheet draws in pixels, its width no more than these.
pub const TOGGLE_CELLS: u32 = 4;
/// The segments a gauge is drawn in, and the cells they take together.
pub const GAUGE_SEGMENTS: u32 = 20;
pub const GAUGE_CELLS: u32 = 15;
/// The cells that a gauge takes in the panel under a page's tiles, beside the pictures of what it moves.
pub const PANEL_GAUGE_CELLS: u32 = 9;
/// The size of the type in a row of steps in a box, as a percentage of the type of the box's values. Two boxes with 16
/// steps each fit side by side in the smallest window.
pub const STEPS_TYPE_PERCENT: u32 = 80;
