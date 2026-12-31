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

/// How tall a page draws a drawing: as tall as the room under what is over it, for which its lines are chosen, such as
/// the piano roll's, so that it never scrolls; or as tall as its own lines, the page scrolling where they do not fit.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiDrawingHeight {
    Room,
    OwnLines,
}

/// A drawing with the caption on the line above it. The target is that of the drawing where the page's cursor can be in
/// it, such as a pattern's steps.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiDrawing {
    pub target: Option<UiTargetId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub caption: Option<String>,
    pub height: UiDrawingHeight,
    pub drawing: Drawing,
}

impl UiDrawing {
    pub fn new(target: Option<UiTargetId>, drawing: Drawing) -> UiDrawing {
        UiDrawing { target, caption: None, height: UiDrawingHeight::OwnLines, drawing }
    }

    pub fn with_caption(self, caption: &str) -> UiDrawing {
        UiDrawing { caption: Some(caption.to_string()), ..self }
    }

    pub fn from_lines(lines: &[Text]) -> UiDrawing {
        UiDrawing::new(None, Drawing::from_lines(lines))
    }
}
