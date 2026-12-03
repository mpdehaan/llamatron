// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts Tape shows.

use super::names;

pub const MSG_NAME_SHOWN: &str = "Tape";
pub const MSG_DRIVE_LABEL: &str = "FX {number} drive";
pub const MSG_SPEED_LABEL: &str = "FX {number} speed";
pub const MSG_BUMP_LABEL: &str = "FX {number} bump";
pub const MSG_DRIVE_SHOWN: &str = "Drive";
pub const MSG_SPEED_SHOWN: &str = "Speed";
pub const MSG_BUMP_SHOWN: &str = "Bump";
pub static MSG_SPEED_NAMES: &[(&str, &str)] = &[
    (names::IPS_7, "7.5 IPS"),
    (names::IPS_15, "15 IPS"),
    (names::IPS_30, "30 IPS"),
];
