// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The bar across the top of the window.

use llamatron_model::commands::bars::TopBarPart;
use llamatron_model::commands::command::Command;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::button_bar::UiBarButton;
use crate::window::glass::UiGlassColor;

/// Whether the box's look is switched off by its power key, the bar's last; from the bar's left, after the sidebar's
/// mode keys, Back to Arrange; the set's file name; the set's buttons; the song's
/// button; the Song wizard's; the buttons filling from the bar's right, the keys list and the power key last; and the
/// clock. The keys' cursor is on the button of an action while the keys are on the bar. The bar's parts leave it in the
/// model's order as the window narrows, only those that do not fit.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTopBarDescription {
    pub is_off: bool,
    pub leaving_order: Vec<Vec<TopBarPart>>,
    pub arrange_buttons: Vec<UiBarButton>,
    pub set_name: String,
    pub set_buttons: Vec<UiBarButton>,
    pub song: UiSongButton,
    pub wizard_buttons: Vec<UiBarButton>,
    pub buttons: Vec<UiBarButton>,
    pub clock_text: String,
    pub cursor: Option<Command>,
    pub glass_color: UiGlassColor,
    /// The size of the glass's type, as a percentage of the size its tokens declare.
    #[ts(type = "number")]
    pub type_size_percent: i64,
}

/// The current song's button, split in two: its main part shows the song's name and opens the song's settings page;
/// its ▾ drops down the set's songs.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiSongButton {
    pub name: String,
    pub settings: Option<UiBarButton>,
    pub songs: Option<UiBarButton>,
}
