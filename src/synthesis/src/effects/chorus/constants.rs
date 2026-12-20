// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names of the chorus's own settings and of its circuits, as the set file and the spec write them.

/// The effect's name, as an effect block names it.
pub const NAME: &str = "chorus";

pub const CIRCUIT: &str = "chorus_circuit";
pub const SPEED: &str = "chorus_speed";
pub const DEPTH: &str = "chorus_depth";
pub const TONE: &str = "chorus_tone";
pub const AGE: &str = "chorus_age";
pub const WIDTH: &str = "chorus_width";
/// The circuits.
pub const ENSEMBLE_1: &str = "ensemble_1";
pub const SLOW: &str = "slow";
/// Every circuit, in the order the Circuit field holds them.
pub const CIRCUITS: &[&str] = &[ENSEMBLE_1, SLOW];
