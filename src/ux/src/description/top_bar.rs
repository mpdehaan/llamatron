// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The bar across the top of the window.

use llamatron_model::commands::command::Command;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::button_bar::UiBarButton;
use crate::window::glass::UiGlassColor;

/// Whether the box's look is switched off by its power key; from the bar's left, the set's file name with the button of
/// the global settings joined to it, the set's buttons, the song's button and the buttons of the sidebar's lists; and
/// the buttons filling from the bar's right, those that play last. The keys' cursor is on the button of an action while
/// the keys are on the bar.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTopBarDescription {
    pub is_off: bool,
    pub set_name: String,
    pub global_button: Option<UiBarButton>,
    pub set_buttons: Vec<UiBarButton>,
    pub song: UiSongButton,
    pub list_buttons: Vec<UiBarButton>,
    pub buttons: Vec<UiBarButton>,
    pub cursor: Option<Command>,
    pub glass_color: UiGlassColor,
    /// The size of the glass's type, as a percentage of the size its tokens declare.
    #[ts(type = "number")]
    pub type_size_percent: i64,
}

/// The current song's button: the song's name, and the button, which drops down the set's songs.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiSongButton {
    pub name: String,
    pub button: Option<UiBarButton>,
}
