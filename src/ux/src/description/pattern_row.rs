// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The row of a clip's patterns, from the first that plays to the last, over the notes of the one chosen in it.

use llamatron_model::pages::lists::ListRowId;
use llamatron_session::navigation::focus::Focus;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::details::{UiFieldDescription, UiPlacedButton};
use crate::window::targets::UiTargetId;

#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiPatternRow {
    pub label: String,
    pub patterns: Vec<UiPlacedPattern>,
    pub adding: UiAddingButton,
    pub buttons: Vec<UiPlacedButton>,
}

/// A pattern at its place in the row, with how many times it plays there.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiPlacedPattern {
    pub target: UiTargetId,
    /// Tells two places of one pattern apart.
    #[serde(skip)]
    pub row: Option<ListRowId>,
    pub name: String,
    pub is_chosen: bool,
    pub count: UiFieldDescription,
}

/// The button at the end of the row that adds a pattern to it.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiAddingButton {
    pub target: UiTargetId,
    pub title: String,
}

impl UiPatternRow {
    /// Every target of the row with the place it is, from the left.
    pub fn places(&self) -> Vec<(UiTargetId, Focus)> {
        let of_pattern = |pattern: &UiPlacedPattern| {
            let name = pattern.row.clone().map(|row| (pattern.target, Focus::Row(row)));
            name.into_iter().chain(pattern.count.place())
        };
        let mut places: Vec<_> = self.patterns.iter().flat_map(of_pattern).collect();
        places.push((self.adding.target, Focus::NewItem));
        places.extend(self.buttons.iter().map(UiPlacedButton::place));
        places
    }

    /// The place of the name of the pattern chosen.
    pub fn chosen_place(&self) -> Option<Focus> {
        self.patterns.iter().find(|pattern| pattern.is_chosen)?.row.clone().map(Focus::Row)
    }

    pub fn counts(&self) -> impl Iterator<Item = &UiFieldDescription> {
        self.patterns.iter().map(|pattern| &pattern.count)
    }
}
