// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts Reverb 2 shows.

use super::names;

pub const MSG_NAME_SHOWN: &str = "Reverb 2";
pub const MSG_PROGRAM_LABEL: &str = "FX {number} program";
pub const MSG_DECAY_LABEL: &str = "FX {number} decay";
pub const MSG_PRE_DELAY_LABEL: &str = "FX {number} pre-delay";
pub const MSG_POSITION_LABEL: &str = "FX {number} position";
pub const MSG_DIFFUSION_LABEL: &str = "FX {number} diffusion";
pub const MSG_LOW_FACTOR_LABEL: &str = "FX {number} low factor";
pub const MSG_LOW_ROLLOFF_LABEL: &str = "FX {number} low rolloff";
pub const MSG_HIGH_FACTOR_LABEL: &str = "FX {number} high factor";
pub const MSG_HIGH_ROLLOFF_LABEL: &str = "FX {number} high rolloff";
pub const MSG_PROGRAM_SHOWN: &str = "Program";
pub const MSG_DECAY_SHOWN: &str = "Decay";
pub const MSG_PRE_DELAY_SHOWN: &str = "Pre-delay";
pub const MSG_POSITION_SHOWN: &str = "Position";
pub const MSG_DIFFUSION_SHOWN: &str = "Diffusion";
pub const MSG_LOW_FACTOR_SHOWN: &str = "Low factor";
pub const MSG_LOW_ROLLOFF_SHOWN: &str = "Low rolloff";
pub const MSG_HIGH_FACTOR_SHOWN: &str = "High factor";
pub const MSG_HIGH_ROLLOFF_SHOWN: &str = "High rolloff";
pub static MSG_PROGRAM_NAMES: &[(&str, &str)] = &[
    (names::STEREO_ROOM, "Stereo room"),
    (names::ROOM, "Room"),
    (names::PLATE, "Plate"),
    (names::DENSE_PLATE, "Dense plate"),
];
pub static MSG_DIFFUSION_NAMES: &[(&str, &str)] = &[
    (names::LOW, "Low"),
    (names::MEDIUM, "Medium"),
    (names::HIGH, "High"),
];
