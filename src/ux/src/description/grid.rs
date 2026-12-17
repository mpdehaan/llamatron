// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A drawing as the terminal draws it, one fixed cell a character: what a tab or a page shows where the details look
//! has no columns of fields for it yet (a kit's voices, effect blocks, a mod matrix, a pattern's steps and piano roll,
//! a scale's keyboard, a groove's cells, the draws).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::window::targets::UiTargetId;

/// The drawing's lines, each character one cell of the glass; the target that stands for it where the page's cursor
/// can be in it, such as a pattern's steps; and how its cells are marked.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiCharacterGrid {
    pub lines: Vec<String>,
    pub target: Option<UiTargetId>,
    pub marks: Vec<UiGridSpan>,
}

/// Cells of one line of a drawing, from a column, counted from 0, for a width, and how they are marked.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct UiGridSpan {
    pub line: u32,
    pub column: u32,
    pub width: u32,
    pub mark: UiGridMark,
}

/// How cells of a drawing are marked: covered by its own cursor, drawn inverted while the page's cursor is in it; lit,
/// such as the number of the step playing; blocked, a cell that can hold no value there, filled in the glass's unlit
/// ink (the user, 2026-12-14); inherited, a cell showing that its step plays the value its track or song gives, drawn in
/// the unlit ink (1530 A); or dim, text the drawing draws dim, as the text UI drew it, in the ink at half strength
/// (3750 A).
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiGridMark {
    Cursor,
    Lit,
    Blocked,
    Inherited,
    Dim,
}

impl UiCharacterGrid {
    /// The cells marked so.
    pub fn marked(&self, mark: UiGridMark) -> impl Iterator<Item = &UiGridSpan> {
        self.marks.iter().filter(move |span| span.mark == mark)
    }
}
