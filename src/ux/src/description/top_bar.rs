// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The bar across the top of the window.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::UiActionId;
use crate::description::button_bar::UiBarButton;
use crate::description::sidebar::UiButtonDescription;

/// The back arrow's target and hint, which goes home to Arrange from above every page over it; whether the box's look
/// is switched off by its power key, the bar's last; whether a page stands over Arrange; from the bar's left, after the
/// sidebar's mode keys, the set's file name and whether the set has changes not saved; the set's buttons; the song's
/// button; the Song wizard's; the buttons filling from the bar's right, the keys list and the power key last; and the
/// clock. The keys' cursor is on the button of an action while the keys are on the bar.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTopBarDescription {
    pub home: UiButtonDescription,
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
