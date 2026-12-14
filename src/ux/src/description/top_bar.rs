// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The bar across the top of the window.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::UiActionId;
use crate::description::button_bar::UiBarButton;
use crate::description::sidebar::UiButtonDescription;

/// From its left: the program's name, above the sidebar, whose target and hint are the back arrow's, which goes home
/// to Arrange from above every page over it; the program's name's button, the box's power button, and whether the
/// box's look is switched off by it; whether a page stands over Arrange; the set's file name and whether the
/// set has changes not saved; the set's buttons; the song's button; the Song wizard's; the buttons filling from the
/// bar's right; and the clock. The keys' cursor is on the button of an action while the keys are on the bar.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTopBarDescription {
    pub home: UiButtonDescription,
    pub power: Option<UiBarButton>,
    pub is_off: bool,
    pub is_over_arrange: bool,
    pub set_name: String,
    pub is_set_unsaved: bool,
    pub set_buttons: Vec<UiBarButton>,
    pub song: UiSongButton,
    pub wizard_buttons: Vec<UiBarButton>,
    pub buttons: Vec<UiBarButton>,
    pub clock_text: String,
    pub cursor: Option<UiActionId>,
}

/// The current song's button, split in two: its main part shows the song's name and whether the song has changes not
/// saved, and opens the song's settings page; its ▾ drops down the set's songs.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiSongButton {
    pub name: String,
    pub is_unsaved: bool,
    pub settings: Option<UiBarButton>,
    pub songs: Option<UiBarButton>,
}
