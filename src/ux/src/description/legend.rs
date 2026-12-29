// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The short legend at the foot of every page's glass: the page's own keys that act where its cursor is, each a click giving its
//! command as its keys do (2474, LOOP-1.2).

use llamatron_model::commands::command::Command;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::button_bar::UiBarButton;

/// The legend at the foot of the page shown: the squares beside it, the one that shows and hides it in the corner;
/// whether it is shown; its keys, the one that goes back first; and the legends the page's places can have, whose
/// longest its lines have room for, so that nothing over it moves as the cursor does; no keys and no room while it is
/// hidden.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct UiLegendDescription {
    pub squares: Vec<UiBarButton>,
    pub is_shown: bool,
    pub keys: Vec<UiLegendKey>,
    pub rooms: Vec<Vec<UiLegendKey>>,
}

/// A key of the legend: the command a click on it gives, as its keys do (2474); its keys as the key table names them,
/// and its command's title.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiLegendKey {
    pub command: Command,
    pub keys: String,
    pub title: String,
}
