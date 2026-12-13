// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The top bar's capture: what the window cannot know until it holds a set.

use serde::{Deserialize, Serialize};

use crate::description::sidebar::UiButtonDescription;

/// The program's name with the back arrow's target and hint; the set's file name; whether the set, and the current
/// song, have changes not saved; and the clock.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTopBarCapture {
    pub home: UiButtonDescription,
    pub set_name: String,
    pub is_set_unsaved: bool,
    pub is_song_unsaved: bool,
    pub clock_text: String,
}
