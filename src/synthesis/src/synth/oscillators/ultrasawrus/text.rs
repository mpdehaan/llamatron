// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Ultrasawrus.

use crate::constants::spec;

pub const MSG_ULTRASAWRUS_NAME: &str = "Ultrasawrus";
pub const MSG_SAWS_HEADING: &str = "SAWS";
pub const MSG_LAYERS_HEADING: &str = "LAYERS";
pub const MSG_SAWS: &str = "Saws";
pub static MSG_SAWS_NAMES: &[(&str, &str)] = &[
    (spec::SEVEN, "7"),
    (spec::NINE, "9"),
    (spec::SIXTEEN, "16"),
    (spec::THIRTY_TWO, "32"),
    (spec::SIXTY_FOUR, "64"),
];
pub const MSG_SPREAD: &str = "Spread";
pub const MSG_WIDTH: &str = "Width";
pub static MSG_WIDTH_NAMES: &[(&str, &str)] =
    &[(spec::MONO, "Mono"), (spec::HALF, "Half"), (spec::WIDE, "Wide")];
pub const MSG_LOW_CUT: &str = "Low cut";
pub const MSG_OCTAVE_UP: &str = "Octave up";
pub const MSG_OCTAVE_DOWN: &str = "Octave down";
pub const MSG_SUB: &str = "Sub";
pub const MSG_DRIVE: &str = "Drive";
pub const MSG_CHORUS: &str = "Chorus";
pub static MSG_CHORUS_NAMES: &[(&str, &str)] =
    &[(spec::OFF, "Off"), (spec::LIGHT, "Light"), (spec::DEEP, "Deep")];
