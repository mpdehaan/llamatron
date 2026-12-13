// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The text UI's lists, captured from its own list pages, which the window's lists are held to: each mode's list, in
//! groups where the mode has them (the Patterns mode's pattern groups), and the set's songs.

use serde::{Deserialize, Serialize};

use crate::description::sidebar::UiModeId;

/// The text UI's lists, as their file holds them.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiSidebarCapture {
    pub lists: Vec<UiModeList>,
    pub songs: Vec<String>,
}

/// One mode's list: its groups of rows.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiModeList {
    pub mode: UiModeId,
    pub groups: Vec<UiRowGroup>,
}

/// A group of a list's rows, by its name where the mode has groups: its rows' names, and each row's line as the text
/// UI draws it, from its first column to its last.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiRowGroup {
    pub group: Option<String>,
    pub names: Vec<String>,
    pub lines: Vec<String>,
}
