// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names of the Guitar's own settings and of their choices, as the set file and the spec write them.

/// The type's name, as the oscillators' part names it.
pub const NAME: &str = "guitar";

/// The words of its page's two tabs: what the instrument is made of, and what the two hands do on it.
pub(crate) const HARDWARE_TAB: &str = "hardware";
pub(crate) const STYLE_TAB: &str = "style";

pub const PLAYED_WITH: &str = "guitar_played_with";
pub const PICK_POSITION: &str = "guitar_pick_position";
pub const HARDNESS: &str = "guitar_hardness";
pub const STRUM_CHORDS: &str = "guitar_strum_chords";
pub const PICK_NOISE: &str = "guitar_pick_noise";
pub const STRINGS: &str = "guitar_strings";
pub const PALM_MUTE_DEPTH: &str = "guitar_palm_mute_depth";
pub const STRINGS_RING: &str = "guitar_strings_ring";
pub const RING_TIME: &str = "guitar_ring_time";
pub const BASS_RING_TIME: &str = "guitar_bass_ring_time";
pub const ALWAYS_PALM_MUTE: &str = "guitar_always_palm_mute";
pub const BEND_AMOUNT: &str = "guitar_bend_amount";
pub const BEND_TIME: &str = "guitar_bend_time";
pub const PICKUPS: &str = "guitar_pickups";
pub const PICKUP_TYPE: &str = "guitar_pickup_type";
pub const TONE: &str = "guitar_tone";
pub const BODY: &str = "guitar_body";
pub const TUNING: &str = "guitar_tuning";
pub const POSITION: &str = "guitar_position";
/// The Bass mode's own settings.
pub const BASS_PLAYED_WITH: &str = "guitar_bass_played_with";
pub const BASS_STRINGS: &str = "guitar_bass_strings";
pub const BASS_TUNING: &str = "guitar_bass_tuning";
pub const FRETLESS: &str = "guitar_fretless";
pub const MWAH: &str = "guitar_mwah";

/// The words of each choice.
pub const ELECTRIC: &str = "electric";
pub const BASS: &str = "bass";
pub const PLECTRUM: &str = "plectrum";
pub const FINGERS: &str = "fingers";
pub const TAPPING: &str = "tapping";
pub const SLAP: &str = "slap";
pub const MUTED_THUMB: &str = "muted_thumb";
pub const NEXT_NOTE: &str = "next_note";
pub const PLAYED_AGAIN: &str = "played_again";
pub const WRITTEN: &str = "written";
pub(crate) const LIGHT: &str = "light";
pub(crate) const REGULAR: &str = "regular";
pub(crate) const HEAVY: &str = "heavy";
pub const FLAT_WOUND: &str = "flat_wound";
pub const ROUND_WOUND: &str = "round_wound";
pub const NECK: &str = "neck";
pub(crate) const NECK_MIDDLE: &str = "neck_middle";
pub(crate) const MIDDLE: &str = "middle";
pub const MIDDLE_BRIDGE: &str = "middle_bridge";
pub const BRIDGE: &str = "bridge";
pub(crate) const NECK_BRIDGE: &str = "neck_bridge";
pub(crate) const SINGLE_COIL: &str = "single_coil";
pub(crate) const WIDE_SINGLE_COIL: &str = "wide_single_coil";
pub(crate) const TWO_COILS: &str = "two_coils";
pub(crate) const SPLIT: &str = "split";
pub(crate) const SOLID: &str = "solid";
pub(crate) const SEMI_HOLLOW: &str = "semi_hollow";
pub(crate) const HOLLOW: &str = "hollow";
/// The tunings' words, as the Accompaniment's Tuning writes them too.
pub const STANDARD: &str = "standard";
pub const DROP_D: &str = "drop_d";
pub const OPEN_G: &str = "open_g";
pub const OPEN_D: &str = "open_d";
pub const DADGAD: &str = "dadgad";
pub const HALF_STEP_DOWN: &str = "half_step_down";
pub const WHOLE_STEP_DOWN: &str = "whole_step_down";
pub const DROP_C_SHARP: &str = "drop_c_sharp";
pub const DROP_C: &str = "drop_c";
pub const OPEN_E: &str = "open_e";
/// The bass's tunings' words.
pub const FOUR_STRING: &str = "four_string";
pub const FOUR_STRING_DROP_D: &str = "four_string_drop_d";
pub const FOUR_STRING_HALF_STEP_DOWN: &str = "four_string_half_step_down";
pub const FIVE_STRING: &str = "five_string";
