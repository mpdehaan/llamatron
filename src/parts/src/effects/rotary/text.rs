// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the rotary speaker shows.

pub const MSG_NAME_SHOWN: &str = "Rotary";
pub const MSG_SPEED_LABEL: &str = "FX {number} speed";
pub const MSG_DRIVE_LABEL: &str = "FX {number} drive";
pub const MSG_DISTANCE_LABEL: &str = "FX {number} distance";
pub const MSG_WIDTH_LABEL: &str = "FX {number} width";
pub const MSG_BALANCE_LABEL: &str = "FX {number} balance";
pub const MSG_DRUM_SPEED_LABEL: &str = "FX {number} drum speed";
pub const MSG_ACCELERATION_LABEL: &str = "FX {number} acceleration";
pub const MSG_DRUM_SPEED_SHOWN: &str = "Drum speed";
pub const MSG_ACCELERATION_SHOWN: &str = "Acceleration";
pub static MSG_DRUM_SPEED_NAMES: &[(&str, &str)] = &[
    (super::constants::WITH_HORN, "with horn"),
    (super::constants::DRUM_SLOW, "slow"),
    (super::constants::DRUM_STOPPED, "stopped"),
];
pub const MSG_SPEED_SHOWN: &str = "Speed";
pub const MSG_DRIVE_SHOWN: &str = "Drive";
pub const MSG_DISTANCE_SHOWN: &str = "Distance";
pub const MSG_WIDTH_SHOWN: &str = "Width";
pub const MSG_BALANCE_SHOWN: &str = "Balance";
pub const MSG_STOP_SHOWN: &str = "Stop";
pub const MSG_SLOW_SHOWN: &str = "Slow";
pub const MSG_FAST_SHOWN: &str = "Fast";
