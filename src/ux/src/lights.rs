// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What moves at the screen's rate: each light's state and the clock, asked for once a frame while anything plays or
//! blinks.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A light on the page: a description names it, and the report says its state.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(transparent)]
pub struct UiLightId(pub u32);

/// What a light means, the same everywhere: green steady playing, green blinking queued to start, amber blinking
/// queued to stop, dark stopped, red muted, blue soloed. The page paints each.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiLightState {
    Playing,
    QueuedToStart,
    QueuedToStop,
    Stopped,
    Muted,
    Soloed,
}

/// The clock's text and every light's state.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiLightReport {
    pub clock_text: String,
    pub lights: Vec<UiLightReading>,
}

/// One light's state.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiLightReading {
    pub light: UiLightId,
    pub state: UiLightState,
}
