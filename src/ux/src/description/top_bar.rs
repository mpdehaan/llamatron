// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The bar across the top of the window.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::button_bar::BarButton;
use crate::description::sidebar::ButtonDescription;

/// The program's name, above the sidebar, whose target and hint are the back arrow's, which goes home to Arrange from
/// above every page over it; whether a page stands over Arrange; the set's name over the song's; whether the set is saved; the clock; and
/// the top bar's buttons beside it.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TopBarDescription {
    pub home: ButtonDescription,
    pub is_over_arrange: bool,
    pub set_text: String,
    pub song_text: String,
    pub saved_text: String,
    pub clock_text: String,
    pub buttons: Vec<BarButton>,
}
