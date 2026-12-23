// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The path over the page as the page draws it: a part for each page open, from Arrange to the page shown, each its
//! caption and the target a click on it is, the text parting each part from the next, the path's whole text, and the
//! text parting the path from a message close beside it.

use llamatron_model::pages::page::Caption;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::window::targets::UiTargetId;

/// The path: its parts from Arrange's, the text between two parts, the whole of it as one text, said under the
/// pointer, and the text between the path and a status close beside it.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiPathDescription {
    pub parts: Vec<UiPathPart>,
    pub separator: String,
    pub text: String,
    pub status_separator: String,
}

/// A page's part of the path: its caption, whose name a click shows the page by.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiPathPart {
    pub caption: Caption,
    pub target: UiTargetId,
}
