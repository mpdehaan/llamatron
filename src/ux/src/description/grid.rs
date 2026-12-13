// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A drawing as the terminal draws it, one fixed cell a character: what a tab or a page shows where the details look
//! has no columns of fields for it yet (a kit's voices, effect blocks, a mod matrix, a pattern's steps and piano roll,
//! a scale's keyboard, a groove's cells, the draws).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The drawing's lines, each character one cell of the glass.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiCharacterGrid {
    pub lines: Vec<String>,
}
