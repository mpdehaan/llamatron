// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Ultrasawrus.

use crate::constants::spec;

pub(crate) const MSG_ULTRASAWRUS_NAME: &str = "Ultrasawrus";
pub(crate) const MSG_SAWS_HEADING: &str = "SAWS";
pub(crate) const MSG_LAYERS_HEADING: &str = "LAYERS";
pub(crate) const MSG_SAWS: &str = "Saws";
pub(crate) static MSG_SAWS_NAMES: &[(&str, &str)] = &[
    (spec::SEVEN, "7"),
    (spec::NINE, "9"),
    (spec::SIXTEEN, "16"),
    (spec::THIRTY_TWO, "32"),
    (spec::SIXTY_FOUR, "64"),
];
pub(crate) const MSG_WIDTH: &str = "Width";
pub(crate) static MSG_WIDTH_NAMES: &[(&str, &str)] =
    &[(spec::MONO, "Mono"), (spec::HALF, "Half"), (spec::WIDE, "Wide")];
pub(crate) const MSG_LOW_CUT: &str = "Low cut";
pub(crate) const MSG_OCTAVE_UP: &str = "Octave up";
pub(crate) const MSG_OCTAVE_DOWN: &str = "Octave down";
pub(crate) const MSG_SUB: &str = "Sub";
pub(crate) const MSG_CHORUS: &str = "Chorus";
pub(crate) static MSG_CHORUS_NAMES: &[(&str, &str)] =
    &[(spec::OFF, "Off"), (spec::LIGHT, "Light"), (spec::DEEP, "Deep")];
/// What the type offers the Mod Matrix to move, as its Moves picker names it.
pub(crate) const MSG_OCTAVE_UP_OFFER: &str = "Osc / Octave up";
pub(crate) const MSG_OCTAVE_DOWN_OFFER: &str = "Osc / Octave down";
pub(crate) const MSG_SUB_OFFER: &str = "Osc / Sub";
pub(crate) const MSG_DRIVE_OFFER: &str = "Osc / Drive";

/// The presets' names.
pub(crate) const MSG_SAW_CHORDS_PRESET: &str = "Saw chords";
pub(crate) const MSG_SAW_LEAD_PRESET: &str = "Saw lead";
pub(crate) const MSG_SAW_PAD_PRESET: &str = "Saw pad";
pub(crate) const MSG_SAW_STAB_PRESET: &str = "Saw stab";
pub(crate) const MSG_SAW_BASS_PRESET: &str = "Saw bass";
pub(crate) const MSG_SAW_CHORDS_OCTAVES_PRESET: &str = "Saw chords (Octaves)";
