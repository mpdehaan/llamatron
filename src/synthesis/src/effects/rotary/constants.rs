// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names of the rotary speaker's own settings, as the set file and the spec write them.

pub const SPEED: &str = "rotary_speed_step";
pub(crate) const DRIVE: &str = "rotary_drive";
pub(crate) const DISTANCE: &str = "rotary_distance";
pub(crate) const WIDTH: &str = "rotary_width";
pub(crate) const BALANCE: &str = "rotary_balance";
pub(crate) const DRUM_SPEED: &str = "rotary_drum_speed";
pub(crate) const ACCELERATION: &str = "rotary_acceleration";
/// What the drum's speed does: follow the horn's, stay slow, or stay stopped.
pub(crate) const WITH_HORN: &str = "with_horn";
pub(crate) const DRUM_SLOW: &str = "slow";
pub(crate) const DRUM_STOPPED: &str = "stopped";
/// The steps of the speed.
pub const STOP: i64 = 0;
pub(crate) const SLOW: i64 = 1;
pub(crate) const FAST: i64 = 2;
