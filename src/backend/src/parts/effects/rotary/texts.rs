// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the rotary speaker shows.

use super::names;

pub const MSG_NAME_SHOWN: &str = "Rotary";
pub const MSG_SPEED_LABEL: &str = "FX {number} speed";
pub const MSG_SPEED_CC_LABEL: &str = "FX {number} speed CC";
pub const MSG_CC_AT_ZERO_LABEL: &str = "FX {number} CC at 0";
pub const MSG_VOLUME_LABEL: &str = "FX {number} volume";
pub const MSG_DISTANCE_LABEL: &str = "FX {number} distance";
pub const MSG_WIDTH_LABEL: &str = "FX {number} width";
pub const MSG_BALANCE_LABEL: &str = "FX {number} balance";
pub const MSG_SPEED_SHOWN: &str = "Speed";
pub const MSG_SPEED_CC_SHOWN: &str = "Speed CC";
pub const MSG_CC_AT_ZERO_SHOWN: &str = "CC at 0";
pub const MSG_VOLUME_SHOWN: &str = "Volume";
pub const MSG_DISTANCE_SHOWN: &str = "Distance";
pub const MSG_WIDTH_SHOWN: &str = "Width";
pub const MSG_BALANCE_SHOWN: &str = "Balance";
pub static MSG_SPEED_NAMES: &[(&str, &str)] = &[
    (names::STOP, "Stop"),
    (names::SLOW, "Slow"),
    (names::FAST, "Fast"),
];
