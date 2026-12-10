// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts Reverb 1 shows.

use super::constants;

pub const MSG_NAME_SHOWN: &str = "Reverb 1";
pub const MSG_PROGRAM_LABEL: &str = "FX {number} program";
pub const MSG_BASS_LABEL: &str = "FX {number} bass";
pub const MSG_MID_LABEL: &str = "FX {number} mid";
pub const MSG_CROSSOVER_LABEL: &str = "FX {number} crossover";
pub const MSG_TREBLE_DECAY_LABEL: &str = "FX {number} treble decay";
pub const MSG_DEPTH_LABEL: &str = "FX {number} depth";
pub const MSG_PRE_DELAY_LABEL: &str = "FX {number} pre-delay";
pub const MSG_DIFFUSION_LABEL: &str = "FX {number} diffusion";
pub const MSG_MODE_ENHANCE_LABEL: &str = "FX {number} mode enhance";
pub const MSG_DECAY_OPTIMUM_LABEL: &str = "FX {number} decay optim.";
pub const MSG_PROGRAM_SHOWN: &str = "Program";
pub const MSG_BASS_SHOWN: &str = "Bass";
pub const MSG_MID_SHOWN: &str = "Mid";
pub const MSG_CROSSOVER_SHOWN: &str = "Crossover";
pub const MSG_TREBLE_DECAY_SHOWN: &str = "Treble decay";
pub const MSG_DEPTH_SHOWN: &str = "Depth";
pub const MSG_PRE_DELAY_SHOWN: &str = "Pre-delay";
pub const MSG_DIFFUSION_SHOWN: &str = "Diffusion";
pub const MSG_MODE_ENHANCE_SHOWN: &str = "Mode enhance";
pub const MSG_DECAY_OPTIMUM_SHOWN: &str = "Decay optim.";
pub static MSG_PROGRAM_NAMES: &[(&str, &str)] = &[
    (constants::SMALL_HALL, "Small hall"),
    (constants::VOCAL_PLATE, "Vocal plate"),
    (constants::LARGE_HALL, "Large hall"),
    (constants::CHAMBER, "Chamber"),
    (constants::PERCUSSION_PLATE, "Percussion plate"),
    (constants::SMALL_HALL_2, "Small hall 2"),
    (constants::ROOM, "Room"),
    (constants::CONSTANT_PLATE, "Constant plate"),
    (constants::CHORUS, "Chorus"),
];
