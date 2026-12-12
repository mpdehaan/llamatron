// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of MechaDrum (Kit).

use super::VOICE_COUNT;

/// The name each voice starts with, slot by slot.
pub static MSG_KIT_VOICE_NAMES: [&str; VOICE_COUNT] = [
    "Kick",
    "Kick 2",
    "Snare",
    "Karplus",
    "Low tom",
    "Mid tom",
    "High tom",
    "Closed hat",
    "Open hat",
    "Rim",
    "Clap",
    "Cowbell",
];

pub(crate) const MSG_KIT_NAME: &str = "MechaDrum (Kit)";
pub(crate) const MSG_KIT_VOICES_HEADING: &str = "VOICES";
pub(crate) const MSG_KIT_MIX_HEADING: &str = "MIX";
pub const MSG_LEVEL: &str = "Level";
pub(crate) const MSG_PAN: &str = "Pan";
pub(crate) const MSG_PAN_UNIT: &str = "{number:+d}";
pub const MSG_NOTE: &str = "Note";
