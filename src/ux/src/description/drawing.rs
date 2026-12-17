// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A drawing on a page: what a tab or a page shows where the details look has no columns of fields for it (a kit's
//! voices, a pattern's steps and piano roll, a scale's keyboard, a groove's cells, the draws), with the target that
//! stands for it.

use llamatron_drawing::drawn::Drawing;
use llamatron_drawing::text::Text;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::window::targets::UiTargetId;

/// A drawing, and the target that stands for it where the page's cursor can be in it, such as a pattern's steps.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiDrawing {
    pub target: Option<UiTargetId>,
    pub drawing: Drawing,
}

impl UiDrawing {
    /// Drawn lines as the glass shows them, with no target.
    pub fn from_lines(lines: &[Text]) -> UiDrawing {
        UiDrawing { target: None, drawing: Drawing::from_lines(lines) }
    }
}
