// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The line over the page as the page draws it: the llama, which shows Arrange, and a place for each kind of thing,
//! which names the thing that belongs to the page shown or is blank.

use llamatron_core::editing::icon::Icon;
use llamatron_session::navigation::open_pages::VisitId;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::button_bar::UiBarButton;
use crate::window::targets::UiTargetId;

/// The line over the page: the page shown, by its opening, which tells it from every other page open; the llama's button
/// and the word in it, whether Arrange is the page shown, its places from the left, a blank one none, and where the keys'
/// cursor is while the keys are on the line, counted over the llama and the places that are not blank.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiContextBarDescription {
    pub visit: VisitId,
    pub llama: Option<UiBarButton>,
    pub llama_word: String,
    pub is_on_arrange: bool,
    pub places: Vec<Option<UiContextCell>>,
    pub cursor: Option<usize>,
}

/// A place that names a thing: what a click on it is, the thing's icon, the word of its kind, its name, and whether its
/// page is the page shown.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiContextCell {
    pub target: UiTargetId,
    pub icon: Icon,
    pub kind: String,
    pub name: String,
    pub is_shown: bool,
}
