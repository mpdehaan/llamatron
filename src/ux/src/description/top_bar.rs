// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The bar across the top of the window.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::sidebar::ButtonDescription;

/// The program's name, above the sidebar, which goes home to Arrange; the pages open over Arrange, as breadcrumbs
/// standing above the page; the set's name over the song's; whether the set is saved; the clock; and the Play and Stop
/// buttons beside it, each saying under the pointer what it does with its key, Play lit while something plays.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TopBarDescription {
    pub home: ButtonDescription,
    pub breadcrumbs: Vec<String>,
    pub set_text: String,
    pub song_text: String,
    pub saved_text: String,
    pub clock_text: String,
    pub play: ButtonDescription,
    pub stop: ButtonDescription,
    pub is_playing: bool,
}
