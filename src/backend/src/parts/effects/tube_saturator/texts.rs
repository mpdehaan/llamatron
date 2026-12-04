// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts Tube Saturator shows.

use super::names;

pub const MSG_NAME_SHOWN: &str = "Tube Saturator";
pub const MSG_PENTODE_LABEL: &str = "FX {number} pentode";
pub const MSG_TRIODE_LABEL: &str = "FX {number} triode";
pub const MSG_IRON_LABEL: &str = "FX {number} iron";
pub const MSG_SATURATION_ON_LABEL: &str = "FX {number} saturation on";
pub const MSG_SATURATION_LABEL: &str = "FX {number} saturation";
pub const MSG_TONE_LABEL: &str = "FX {number} saturation tone";
pub const MSG_ALT_TUBE_LABEL: &str = "FX {number} alt tube";
pub const MSG_AIR_LABEL: &str = "FX {number} air";
pub const MSG_PENTODE_SHOWN: &str = "Pentode";
pub const MSG_TRIODE_SHOWN: &str = "Triode";
pub const MSG_IRON_SHOWN: &str = "Iron";
pub const MSG_SATURATION_SHOWN: &str = "Saturation";
pub const MSG_TONE_SHOWN: &str = "Sat. tone";
pub const MSG_ALT_TUBE_SHOWN: &str = "Alt tube";
pub const MSG_AIR_SHOWN: &str = "Air";
pub static MSG_TONE_NAMES: &[(&str, &str)] = &[
    (names::LOW, "Low"),
    (names::FLAT, "Flat"),
    (names::HIGH, "High"),
];
