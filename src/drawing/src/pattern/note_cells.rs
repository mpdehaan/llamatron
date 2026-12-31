// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Makes the cells of a row of a pattern's grid: what a note on a step looks like, how much of the step it fills, and the
//! mark on it.

use std::ops::Range;

use llamatron_math::constants::units::HALVES;
use llamatron_math::Rational;
use llamatron_model::objects::pattern::roll_notes::RollNote;
use llamatron_model::objects::pattern::rows::DEFAULT_RATCHET;

use crate::pattern::note_rows::NoteRows;
use crate::pattern_grid::{CellEdge, CellKind, CoveringNote, RollCell, CELL_DOTS};

/// The narrowest note, in dots across its first cell, that a mark in its middle has room on beside the signs at its
/// corners.
const LEAST_MARKED_DOTS: u32 = 14;

/// The cells of a row on the steps on screen, each with its step and the edge before it, and the step the cursor is on
/// where it is on this row.
pub(super) fn row_cells(
    rows: &dyn NoteRows,
    row: i64,
    on_screen: Range<usize>,
    cursor_step: Option<usize>,
) -> Vec<(usize, CellEdge, RollCell)> {
    let first = on_screen.start;
    let cell = |step: usize| {
        let selected = cursor_step == Some(step);
        let Some(note) = rows.note_on(row, step) else {
            let empty = RollCell { selected, ..RollCell::of(CellKind::Empty) };
            return (step, CellEdge::Divider, empty);
        };
        let is_inside = note.first_step() < step && step > first;
        let edge = if is_inside { CellEdge::Covered } else { CellEdge::Divider };
        (step, edge, RollCell { selected, ..covered_cell(rows, &note, step) })
    };
    on_screen.map(cell).collect()
}

/// The dots across a part of a step fills, rounded to the nearest dot, but never to none or to the whole cell.
fn filled_dots(part: Rational) -> u32 {
    let twice = HALVES as i128;
    let dots = (part.numerator() * i128::from(CELL_DOTS) * twice + part.denominator())
        .div_euclid(part.denominator() * twice);
    (dots as u32).clamp(1, CELL_DOTS - 1)
}

/// How many dots across a note's cell on a step fills: its last cell only as much of a step as the note lasts there.
fn note_dots(note: &RollNote, step: usize) -> u32 {
    if step == note.last_step() {
        note.part_of_last_step().map_or(CELL_DOTS, filled_dots)
    } else {
        CELL_DOTS
    }
}

fn covered_cell(rows: &dyn NoteRows, note: &RollNote, step: usize) -> RollCell {
    let settings = rows.note_settings(note);
    let covering = CoveringNote {
        start: note.first_step(),
        settings,
        repeats_in_first_step: rows.repeats_in_first_step(note),
    };
    let (kind, dots) = (rows.note_kind(note), note_dots(note, step));
    let has_room = settings.ratchet == DEFAULT_RATCHET && dots >= LEAST_MARKED_DOTS;
    let is_marked = note.first_step() == step && kind != CellKind::Ghost && has_room;
    let mark = if is_marked { rows.note_mark(note) } else { None };
    RollCell { mark, note: Some(covering), dots, ..RollCell::of(kind) }
}
