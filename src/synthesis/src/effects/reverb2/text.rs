// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts Reverb 2 shows.

use super::constants;

pub(crate) const MSG_NAME_SHOWN: &str = "Reverb 2";
pub(crate) const MSG_PROGRAM_LABEL: &str = "FX {number} program";
pub(crate) const MSG_DECAY_LABEL: &str = "FX {number} decay";
pub(crate) const MSG_PRE_DELAY_LABEL: &str = "FX {number} pre-delay";
pub(crate) const MSG_POSITION_LABEL: &str = "FX {number} position";
pub(crate) const MSG_DIFFUSION_LABEL: &str = "FX {number} diffusion";
pub(crate) const MSG_LOW_FACTOR_LABEL: &str = "FX {number} low factor";
pub(crate) const MSG_LOW_ROLLOFF_LABEL: &str = "FX {number} low rolloff";
pub(crate) const MSG_HIGH_FACTOR_LABEL: &str = "FX {number} high factor";
pub(crate) const MSG_HIGH_ROLLOFF_LABEL: &str = "FX {number} high rolloff";
pub(crate) const MSG_PROGRAM_SHOWN: &str = "Program";
pub(crate) const MSG_DECAY_SHOWN: &str = "Decay";
pub(crate) const MSG_PRE_DELAY_SHOWN: &str = "Pre-delay";
pub(crate) const MSG_POSITION_SHOWN: &str = "Position";
pub(crate) const MSG_DIFFUSION_SHOWN: &str = "Diffusion";
pub(crate) const MSG_LOW_FACTOR_SHOWN: &str = "Low factor";
pub(crate) const MSG_LOW_ROLLOFF_SHOWN: &str = "Low rolloff";
pub(crate) const MSG_HIGH_FACTOR_SHOWN: &str = "High factor";
pub(crate) const MSG_HIGH_ROLLOFF_SHOWN: &str = "High rolloff";
pub(crate) static MSG_PROGRAM_NAMES: &[(&str, &str)] = &[
    (constants::STEREO_ROOM, "Stereo room"),
    (constants::ROOM, "Room"),
    (constants::PLATE, "Plate"),
    (constants::DENSE_PLATE, "Dense plate"),
];
pub(crate) static MSG_DIFFUSION_NAMES: &[(&str, &str)] =
    &[(constants::LOW, "Low"), (constants::MEDIUM, "Medium"), (constants::HIGH, "High")];
