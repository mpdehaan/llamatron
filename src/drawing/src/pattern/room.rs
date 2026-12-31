// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The room a pattern's drawing has, and the size of the cells it draws in it.

use crate::drawn::LineKind;
use crate::pattern_grid::CELL_WIDTH;

/// The characters across a cell of a grid, and the kind of its lines, which says how high a row is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellSize {
    pub width: usize,
    pub line_kind: LineKind,
}

pub const ROLL_CELLS: CellSize = CellSize { width: CELL_WIDTH, line_kind: LineKind::NoteRow };

/// The characters across, and how many lines fit down of those that notes are on and of those of text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PatternRoom {
    pub width: usize,
    pub note_rows: usize,
    pub text_lines: usize,
}

impl PatternRoom {
    pub fn height(&self, line_kind: LineKind) -> usize {
        match line_kind {
            LineKind::NoteRow => self.note_rows,
            LineKind::Text | LineKind::EditedRow => self.text_lines,
        }
    }
}
