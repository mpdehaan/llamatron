// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the window of the set's patterns shows besides its list of rows, its search box and its buttons.

use llamatron_core::editing::icon::Icon;
use serde::Serialize;
use ts_rs::TS;

use crate::description::details::UiBoxButton;
use crate::description::pattern_row::UiAddingButton;
use crate::lights::UiLightId;
use crate::window::targets::UiTargetId;

#[derive(Serialize, TS, Clone, Debug, PartialEq)]
pub struct UiPatternsPart {
    /// The buttons that choose what sorts the rows of the list.
    pub views: Vec<UiBoxButton>,
    pub add_group: Option<UiAddingButton>,
    pub search_placeholder: String,
    pub has_search_keys: bool,
    /// The row chosen and how many patterns it shows, beside the search box.
    pub heading: String,
    pub tiles: Vec<UiPatternTile>,
    pub new_pattern: Option<UiAddingButton>,
    pub play_hint: String,
    pub facts: UiPatternFacts,
    /// What the cursor is on, but for a row of the list and the search box.
    pub cursor: Option<UiTargetId>,
}

/// A pattern's tile, whose picture comes with the window's other pictures, by the pattern's name. A press on its name and
/// on its play button are told from one on the rest of it by their own targets.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
pub struct UiPatternTile {
    pub target: UiTargetId,
    pub play: UiTargetId,
    pub rename: UiTargetId,
    pub name: String,
    pub icon: Icon,
    /// Its light while the pattern is listened to; none while it is not.
    pub light: Option<UiLightId>,
}

/// What the cursor is on, in words: a pattern's name, its kind, length and group, and the clips that play it; or the row
/// chosen and how many patterns it shows.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
pub struct UiPatternFacts {
    pub name: String,
    pub facts: String,
    pub uses: String,
}
