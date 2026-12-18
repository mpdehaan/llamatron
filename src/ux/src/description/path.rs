// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The path over the page as the page draws it: a part for each page open, from Arrange to the page shown, each its
//! caption and the target a click on it is, and the text parting each part from the next.

use llamatron_model::pages::page::Caption;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::window::targets::UiTargetId;

/// The path: its parts from Arrange's, and the text between two parts.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiPathDescription {
    pub parts: Vec<UiPathPart>,
    pub separator: String,
}

/// A page's part of the path: its caption, whose name a click shows the page by.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiPathPart {
    pub caption: Caption,
    pub target: UiTargetId,
}
