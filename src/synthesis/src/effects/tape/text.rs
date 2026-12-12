// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts Tape shows.

use super::constants;

pub(crate) const MSG_NAME_SHOWN: &str = "Tape";
pub(crate) const MSG_DRIVE_LABEL: &str = "FX {number} drive";
pub(crate) const MSG_SPEED_LABEL: &str = "FX {number} speed";
pub(crate) const MSG_BUMP_LABEL: &str = "FX {number} bump";
pub(crate) const MSG_WOW_LABEL: &str = "FX {number} wow";
pub(crate) const MSG_FLUTTER_LABEL: &str = "FX {number} flutter";
pub(crate) const MSG_ASPERITY_LABEL: &str = "FX {number} asperity";
pub(crate) const MSG_HISS_LABEL: &str = "FX {number} hiss";
pub(crate) const MSG_WEAR_LABEL: &str = "FX {number} wear";
pub(crate) const MSG_DROPOUTS_LABEL: &str = "FX {number} dropouts";
pub(crate) const MSG_SERVICE_HEADING: &str = "SERVICE";
pub(crate) const MSG_WOW_SHOWN: &str = "Wow";
pub(crate) const MSG_FLUTTER_SHOWN: &str = "Flutter";
pub(crate) const MSG_ASPERITY_SHOWN: &str = "Asperity";
pub(crate) const MSG_HISS_SHOWN: &str = "Hiss";
pub(crate) const MSG_WEAR_SHOWN: &str = "Wear";
pub(crate) const MSG_DROPOUTS_SHOWN: &str = "Dropouts";
pub(crate) const MSG_DRIVE_SHOWN: &str = "Drive";
pub(crate) const MSG_SPEED_SHOWN: &str = "Speed";
pub(crate) const MSG_BUMP_SHOWN: &str = "Bump";
pub(crate) const MSG_STEREO_LABEL: &str = "FX {number} stereo";
pub(crate) const MSG_STEREO_SHOWN: &str = "Stereo";
pub(crate) static MSG_SPEED_NAMES: &[(&str, &str)] =
    &[(constants::IPS_7, "7.5 IPS"), (constants::IPS_15, "15 IPS"), (constants::IPS_30, "30 IPS")];
