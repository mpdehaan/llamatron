// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Oh3.

use crate::constants::spec;

pub(crate) const MSG_ACID_WAVE: &str = "Wave";
pub(crate) static MSG_ACID_ACID_WAVE_NAMES: &[(&str, &str)] =
    &[(spec::SAW, "Saw"), (spec::SQUARE, "Square")];
pub(crate) const MSG_TUNING: &str = "Tuning";
pub(crate) const MSG_ACID_NAME: &str = "Oh3";

/// The presets' names.
pub(crate) const MSG_SAW_BASS_PRESET: &str = "Saw bass";
pub(crate) const MSG_SQUARE_BASS_PRESET: &str = "Square bass";
pub(crate) const MSG_SAW_LEAD_PRESET: &str = "Saw lead";
pub(crate) const MSG_MODDED_BASS_PRESET: &str = "Modded bass";
pub(crate) const MSG_MODDED_LEAD_PRESET: &str = "Modded lead";
