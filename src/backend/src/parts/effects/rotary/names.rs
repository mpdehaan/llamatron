// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names of the rotary speaker's own settings, as the set file and the spec write them.

/// The effect's name, as an effect block names it.
pub const NAME: &str = "rotary";

pub const SPEED: &str = "rotary_speed_step";
pub const VOLUME: &str = "rotary_volume";
pub const DISTANCE: &str = "rotary_distance";
pub const WIDTH: &str = "rotary_width";
pub const BALANCE: &str = "rotary_balance";
pub const DRUM_SPEED: &str = "rotary_drum_speed";
pub const ACCELERATION: &str = "rotary_acceleration";
/// What the drum's speed does: follow the horn's, stay slow, or stay stopped.
pub const WITH_HORN: &str = "with_horn";
pub const DRUM_SLOW: &str = "slow";
pub const DRUM_STOPPED: &str = "stopped";
/// The steps of the speed.
pub const STOP: i64 = 0;
pub const SLOW: i64 = 1;
pub const FAST: i64 = 2;
