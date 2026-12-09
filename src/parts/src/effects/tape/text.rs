// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts Tape shows.

use super::constants;

pub const MSG_NAME_SHOWN: &str = "Tape";
pub const MSG_DRIVE_LABEL: &str = "FX {number} drive";
pub const MSG_SPEED_LABEL: &str = "FX {number} speed";
pub const MSG_BUMP_LABEL: &str = "FX {number} bump";
pub const MSG_WOW_LABEL: &str = "FX {number} wow";
pub const MSG_FLUTTER_LABEL: &str = "FX {number} flutter";
pub const MSG_ASPERITY_LABEL: &str = "FX {number} asperity";
pub const MSG_HISS_LABEL: &str = "FX {number} hiss";
pub const MSG_WEAR_LABEL: &str = "FX {number} wear";
pub const MSG_DROPOUTS_LABEL: &str = "FX {number} dropouts";
pub const MSG_SERVICE_HEADING: &str = "SERVICE";
pub const MSG_WOW_SHOWN: &str = "Wow";
pub const MSG_FLUTTER_SHOWN: &str = "Flutter";
pub const MSG_ASPERITY_SHOWN: &str = "Asperity";
pub const MSG_HISS_SHOWN: &str = "Hiss";
pub const MSG_WEAR_SHOWN: &str = "Wear";
pub const MSG_DROPOUTS_SHOWN: &str = "Dropouts";
pub const MSG_DRIVE_SHOWN: &str = "Drive";
pub const MSG_SPEED_SHOWN: &str = "Speed";
pub const MSG_BUMP_SHOWN: &str = "Bump";
pub const MSG_STEREO_LABEL: &str = "FX {number} stereo";
pub const MSG_STEREO_SHOWN: &str = "Stereo";
pub static MSG_SPEED_NAMES: &[(&str, &str)] =
    &[(constants::IPS_7, "7.5 IPS"), (constants::IPS_15, "15 IPS"), (constants::IPS_30, "30 IPS")];
