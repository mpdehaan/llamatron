// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the boxes of settings under a page's tiles go: side by side while the glass has the room, one under another
//! where two are short enough or the glass has no more room across, and a long box in columns beside each other unless
//! the page then scrolls farther.

use crate::description::details::{UiColumnDescription, UiColumnFrame};
use crate::looks::details::tiled_column_of;
use crate::looks::measures::{BOX_PADDINGS_CELLS, COLUMN_GAP_CELLS, LABEL_GAP_CELLS};

/// The whole lines and the cells of the glass under the tiles, the gaps between boxes one under another taking the part
/// of a line left over.
const LINES_DOWN: u32 = 9;
const CELLS_ACROSS: u32 = 140;
/// How many cells wider than a stack a box put under it may be.
const WIDER_CELLS: u32 = 4;

/// Boxes one under another, each the columns side by side in it, and the lines and cells that they take.
struct UiBoxStack {
    boxes: Vec<Vec<UiColumnDescription>>,
    lines: u32,
    cells: u32,
}

impl UiBoxStack {
    fn new(columns: Vec<UiColumnDescription>) -> UiBoxStack {
        UiBoxStack {
            lines: lines_down(&columns),
            cells: cells_across(&columns),
            boxes: vec![columns],
        }
    }

    /// Whether a box fits under the others in some lines and without making the stack much wider.
    fn has_room_for(&self, columns: &[UiColumnDescription], lines: u32) -> bool {
        self.lines + lines_down(columns) <= lines
            && cells_across(columns) <= self.cells + WIDER_CELLS
    }

    /// Puts a box under the others.
    fn push(&mut self, columns: Vec<UiColumnDescription>) {
        self.lines += lines_down(&columns);
        self.cells = self.cells.max(cells_across(&columns));
        self.boxes.push(columns);
    }

    /// The stack's columns, each in the frame that says where its box is.
    fn into_columns(self) -> impl Iterator<Item = UiColumnDescription> {
        let framed = |(at, columns): (usize, Vec<UiColumnDescription>)| {
            let first = if at == 0 { UiColumnFrame::Boxed } else { UiColumnFrame::Stacked };
            let frames = std::iter::once(first).chain(std::iter::repeat(UiColumnFrame::Joined));
            let framed = columns.into_iter().zip(frames);
            framed.map(|(column, frame)| UiColumnDescription { frame, ..column })
        };
        self.boxes.into_iter().enumerate().flat_map(framed)
    }
}

/// The boxes of a tab under its page's tiles, a long one in columns; or each in one column, in stacks no longer than the
/// longest box where they can be, where the page then scrolls less.
pub(super) fn stacked_boxes(boxes: Vec<UiColumnDescription>) -> Vec<UiColumnDescription> {
    let longest_box = boxes.iter().map(UiColumnDescription::lines).max().unwrap_or(0);
    let split = placed_stacks(boxes.iter().cloned().map(split_long_box), LINES_DOWN);
    let whole = placed_stacks(boxes.into_iter().map(box_of_one_column), longest_box);
    let stacks = if lines_scrolled(&split) <= lines_scrolled(&whole) { split } else { whole };
    stacks.into_iter().flat_map(UiBoxStack::into_columns).collect()
}

/// Boxes, each put where the glass has room for it: under the box before where both fit in some lines, else beside it,
/// else under the shortest stack of boxes.
fn placed_stacks(
    boxes: impl Iterator<Item = Vec<UiColumnDescription>>,
    lines: u32,
) -> Vec<UiBoxStack> {
    let mut stacks: Vec<UiBoxStack> = Vec::new();
    for columns in boxes {
        let across: u32 = stacks.iter().map(|stack| stack.cells).sum();
        let is_beside = across + cells_across(&columns) <= CELLS_ACROSS;
        let with_room = stacks.iter_mut().rev().find(|stack| stack.has_room_for(&columns, lines));
        if let Some(stack) = with_room {
            stack.push(columns);
        } else if let Some(shortest) =
            stacks.iter_mut().min_by_key(|stack| stack.lines).filter(|_| !is_beside)
        {
            shortest.push(columns);
        } else {
            stacks.push(UiBoxStack::new(columns));
        }
    }
    stacks
}

/// How many lines stacks of boxes are longer than the glass under the tiles.
fn lines_scrolled(stacks: &[UiBoxStack]) -> u32 {
    stacks.iter().map(|stack| stack.lines.saturating_sub(LINES_DOWN)).max().unwrap_or(0)
}

/// A box as the one column it is.
fn box_of_one_column(column: UiColumnDescription) -> Vec<UiColumnDescription> {
    let UiColumnDescription { heading, fields, frame, .. } = column;
    vec![tiled_column_of(heading.as_deref(), fields, frame)]
}

/// A box's columns: itself, or its rows in as many columns as it needs to be no longer than the glass under the tiles,
/// the first under its heading.
fn split_long_box(column: UiColumnDescription) -> Vec<UiColumnDescription> {
    let heading_lines = u32::from(column.heading.is_some());
    let row_lines = column.lines() - heading_lines;
    let count = row_lines.div_ceil(LINES_DOWN - heading_lines).max(1) as usize;
    if count == 1 {
        return box_of_one_column(column);
    }
    let each = column.fields.len().div_ceil(count);
    let mut parts = Vec::new();
    for fields in column.fields.chunks(each) {
        let is_first = parts.is_empty();
        let heading = column.heading.as_deref().filter(|_| is_first);
        parts.push(UiColumnDescription {
            blank_lines_above: if is_first { 0 } else { heading_lines },
            ..tiled_column_of(heading, fields.to_vec(), UiColumnFrame::Joined)
        });
    }
    parts
}

/// The lines a box of columns takes, those of its longest.
fn lines_down(columns: &[UiColumnDescription]) -> u32 {
    columns.iter().map(UiColumnDescription::lines).max().unwrap_or(0)
}

/// The cells a box of columns takes, with the gap to the next box.
fn cells_across(columns: &[UiColumnDescription]) -> u32 {
    let column = |column: &UiColumnDescription| {
        let measure = column.measure;
        measure.label_cells + LABEL_GAP_CELLS + measure.value_cells + BOX_PADDINGS_CELLS
    };
    columns.iter().map(column).sum::<u32>() + COLUMN_GAP_CELLS
}
