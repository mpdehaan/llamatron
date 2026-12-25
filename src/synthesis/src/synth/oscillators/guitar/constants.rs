// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names of the Guitar's own settings and of their choices, as the set file and the spec write them.

/// The type's name, as the oscillators' part names it.
pub const NAME: &str = "guitar";

pub(crate) const PLAYED_WITH: &str = "guitar_played_with";
pub(crate) const PICK_POSITION: &str = "guitar_pick_position";
pub const HARDNESS: &str = "guitar_hardness";
pub(crate) const STRINGS: &str = "guitar_strings";
pub const PALM_MUTE_DEPTH: &str = "guitar_palm_mute_depth";
pub(crate) const LET_RING: &str = "guitar_let_ring";
pub const BEND_AMOUNT: &str = "guitar_bend_amount";
pub const BEND_TIME: &str = "guitar_bend_time";
pub(crate) const PICKUPS: &str = "guitar_pickups";
pub(crate) const PICKUP_TYPE: &str = "guitar_pickup_type";
pub const TONE: &str = "guitar_tone";
pub(crate) const BODY: &str = "guitar_body";
pub(crate) const TUNING: &str = "guitar_tuning";
pub(crate) const POSITION: &str = "guitar_position";

/// The words of each choice.
pub(crate) const ELECTRIC: &str = "electric";
pub(crate) const PLECTRUM: &str = "plectrum";
pub(crate) const FINGERS: &str = "fingers";
pub(crate) const TAPPING: &str = "tapping";
pub(crate) const LIGHT: &str = "light";
pub(crate) const REGULAR: &str = "regular";
pub(crate) const HEAVY: &str = "heavy";
pub(crate) const FLAT_WOUND: &str = "flat_wound";
pub(crate) const NECK: &str = "neck";
pub(crate) const NECK_MIDDLE: &str = "neck_middle";
pub(crate) const MIDDLE: &str = "middle";
pub(crate) const MIDDLE_BRIDGE: &str = "middle_bridge";
pub(crate) const BRIDGE: &str = "bridge";
pub(crate) const NECK_BRIDGE: &str = "neck_bridge";
pub(crate) const SINGLE_COIL: &str = "single_coil";
pub(crate) const WIDE_SINGLE_COIL: &str = "wide_single_coil";
pub(crate) const TWO_COILS: &str = "two_coils";
pub(crate) const SPLIT: &str = "split";
pub(crate) const SOLID: &str = "solid";
pub(crate) const SEMI_HOLLOW: &str = "semi_hollow";
pub(crate) const HOLLOW: &str = "hollow";
pub const HALF_STEP: &str = "half_step";
pub(crate) const WHOLE_STEP: &str = "whole_step";
pub(crate) const STEP_AND_A_HALF: &str = "step_and_a_half";
/// The tunings' words, as the Accompaniment's Tuning writes them too.
pub const STANDARD: &str = "standard";
pub const DROP_D: &str = "drop_d";
pub const OPEN_G: &str = "open_g";
pub const OPEN_D: &str = "open_d";
pub const DADGAD: &str = "dadgad";
