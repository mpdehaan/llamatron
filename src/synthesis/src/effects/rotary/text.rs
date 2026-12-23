// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the rotary speaker shows.

pub(crate) const MSG_NAME_SHOWN: &str = "Rotary";
pub(crate) const MSG_DISTANCE_LABEL: &str = "FX {number} distance";
pub(crate) const MSG_WIDTH_LABEL: &str = "FX {number} width";
pub(crate) const MSG_BALANCE_LABEL: &str = "FX {number} balance";
pub(crate) const MSG_DRUM_SPEED_LABEL: &str = "FX {number} drum speed";
pub(crate) const MSG_ACCELERATION_LABEL: &str = "FX {number} acceleration";
pub(crate) const MSG_DRUM_SPEED_SHOWN: &str = "Drum speed";
pub(crate) const MSG_ACCELERATION_SHOWN: &str = "Acceleration";
pub(crate) static MSG_DRUM_SPEED_NAMES: &[(&str, &str)] = &[
    (super::constants::WITH_HORN, "with horn"),
    (super::constants::DRUM_SLOW, "slow"),
    (super::constants::DRUM_STOPPED, "stopped"),
];
pub(crate) const MSG_DISTANCE_SHOWN: &str = "Distance";
pub(crate) const MSG_WIDTH_SHOWN: &str = "Width";
pub(crate) const MSG_BALANCE_SHOWN: &str = "Balance";
pub(crate) const MSG_STOP_SHOWN: &str = "Stop";
pub(crate) const MSG_SLOW_SHOWN: &str = "Slow";
pub(crate) const MSG_FAST_SHOWN: &str = "Fast";
/// Its picture: its heading, its axis of speed, and its curves' names.
pub(crate) const MSG_TURNS_PICTURE: &str = "Rotor speed";
pub(crate) const MSG_TURNS_AXIS: &str = "Turns a second";
pub(crate) const MSG_HORN: &str = "Horn";
pub(crate) const MSG_DRUM: &str = "Drum";
pub(crate) const MSG_HORN_SET: &str = "Horn at this Speed";
