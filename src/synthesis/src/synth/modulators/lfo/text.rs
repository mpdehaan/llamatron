// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of LFO.

use crate::constants::spec;

pub(crate) const MSG_LFO_NAME: &str = "LFO";
pub(crate) const MSG_SHAPE: &str = "LFO {number} shape";
pub(crate) const MSG_SYNC: &str = "LFO {number} sync";
pub(crate) const MSG_SHORT_SYNC: &str = "Sync";
pub(crate) const MSG_SPEED: &str = "LFO {number} speed";
pub(crate) const MSG_DIVISION: &str = "LFO {number} division";
pub(crate) const MSG_SHORT_KEY: &str = "Key";
pub(crate) const MSG_FADE_IN: &str = "LFO {number} fade in";
pub(crate) const MSG_SHORT_FADE_IN: &str = "Fade in";
pub(crate) const MSG_FADE_IN_OFF: &str = "off";
pub(crate) const MSG_RESTART: &str = "LFO {number} restart";
pub(crate) const MSG_SHORT_RESTART: &str = "Restart";
pub(crate) static MSG_RESTART_NAMES: &[(&str, &str)] = &[
    (spec::EACH_NOTE, "Each note"),
    (spec::EACH_SCENE, "Each scene"),
    (spec::ON_PLAY, "On play"),
    (spec::NEVER, "Never"),
];
/// What the LFO offers the Mod Matrix, after its slot's name: itself, named by its slot, and its rate.
pub(crate) const MSG_SLOT_ITSELF: &str = "";
pub(crate) const MSG_RATE_OFFER: &str = "Rate";
