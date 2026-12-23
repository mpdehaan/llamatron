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

/// The presets' names.
pub(crate) const MSG_KIT_PRESET: &str = "Kit";
pub(crate) const MSG_HOUSE_KIT_PRESET: &str = "House kit";
pub(crate) const MSG_TECHNO_KIT_PRESET: &str = "Techno kit";
pub(crate) const MSG_ELECTRO_KIT_PRESET: &str = "Electro kit";
pub(crate) const MSG_HIP_HOP_KIT_PRESET: &str = "Hip hop kit";
pub(crate) const MSG_POP_KIT_PRESET: &str = "Pop kit";
pub(crate) const MSG_SOFT_KIT_PRESET: &str = "Soft kit";
pub(crate) const MSG_GLITCH_KIT_PRESET: &str = "Glitch kit";
/// Why a kit has no picture beside its voices'.
pub(crate) const MSG_KIT_DRAWN_BY_ITS_VOICES: &str = "Each voice of a kit is drawn by its own hit.";
