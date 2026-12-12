// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the Modulators slots show: each setting's label, filled with its slot's number, its short label beside
//! it, the names of the choices beside the words the file writes, the units, and each type's name.

use crate::constants::spec;

pub(crate) const MSG_ON: &str = "LFO {number} on";
pub(crate) const MSG_SHORT_ON: &str = "On";
pub(crate) const MSG_LFO_NAME: &str = "LFO";
pub(crate) const MSG_SNAIL_NAME: &str = "Snail";
pub(crate) const MSG_SHAPE: &str = "LFO {number} shape";
pub(crate) const MSG_SHORT_SHAPE: &str = "Shape";
pub(crate) const MSG_SINE: &str = "Sine";
pub(crate) const MSG_TRIANGLE: &str = "Triangle";
pub(crate) const MSG_SAW_UP: &str = "Saw up";
pub(crate) const MSG_SAW_DOWN: &str = "Saw down";
pub(crate) const MSG_SQUARE: &str = "Square";
pub(crate) const MSG_SAMPLE_AND_HOLD: &str = "Sample & Hold";
pub(crate) const MSG_SMOOTH_RANDOM: &str = "Smooth random";
pub(crate) const MSG_SYNC: &str = "LFO {number} sync";
pub(crate) const MSG_SHORT_SYNC: &str = "Sync";
pub(crate) const MSG_SPEED: &str = "LFO {number} speed";
pub(crate) const MSG_SHORT_SPEED: &str = "Speed";
/// The Speeds, slowest first, as their picker lists them.
pub(crate) static MSG_SPEED_NAMES: &[(&str, &str)] = &[
    (spec::LOW, "Low"),
    (spec::MEDIUM, "Medium"),
    (spec::HIGH, "High"),
    (spec::VERY_HIGH, "Very High"),
];
pub(crate) const MSG_DIVISION: &str = "LFO {number} division";
pub const MSG_RATE: &str = "LFO {number} rate";
pub const MSG_RATIO: &str = "LFO {number} ratio";
/// The short label a Rate, a Ratio and a Division all show, standing in one place.
pub(crate) const MSG_SHORT_RATE: &str = "Rate";
/// The divisions of the beat a Tempo LFO's cycle lasts, as the file writes them, longest first: a note value, dotted
/// (half as long again) or a triplet (two thirds as long), from sixteen bars down to a sixty-fourth.
pub(crate) static MSG_DIVISION_NAMES: &[(&str, &str)] = &[
    ("16/1", "16 bars"),
    ("8/1", "8 bars"),
    ("4/1", "4 bars"),
    ("2/1", "2 bars"),
    ("1/1", "1 bar"),
    ("1/2", "1/2"),
    ("1/2d", "1/2 dotted"),
    ("1/2t", "1/2 triplet"),
    ("1/4", "1/4"),
    ("1/4d", "1/4 dotted"),
    ("1/4t", "1/4 triplet"),
    ("1/8", "1/8"),
    ("1/8d", "1/8 dotted"),
    ("1/8t", "1/8 triplet"),
    ("1/16", "1/16"),
    ("1/16d", "1/16 dotted"),
    ("1/16t", "1/16 triplet"),
    ("1/32", "1/32"),
    ("1/32d", "1/32 dotted"),
    ("1/32t", "1/32 triplet"),
    ("1/64", "1/64"),
    ("1/64d", "1/64 dotted"),
    ("1/64t", "1/64 triplet"),
];
pub const MSG_KEY: &str = "LFO {number} key";
pub(crate) const MSG_SHORT_KEY: &str = "Key";
pub(crate) const MSG_FADE_IN: &str = "LFO {number} fade in";
pub(crate) const MSG_SHORT_FADE_IN: &str = "Fade in";
pub(crate) const MSG_FADE_IN_OFF: &str = "off";
pub(crate) const MSG_RESTART: &str = "LFO {number} restart";
pub(crate) const MSG_SHORT_RESTART: &str = "Restart";
pub(crate) static MSG_RESTART_NAMES: &[(&str, &str)] = &[
    (spec::EACH_NOTE, "Each note"),
    (spec::EACH_SCENE, "Each scene"),
    (spec::ON_PLAY, "On play"),
    (spec::NEVER, "Never"),
];
pub(crate) const MSG_SLOW: &str = "LFO {number} slow";
pub(crate) const MSG_SHORT_SLOW: &str = "A";
pub(crate) const MSG_SLOWER: &str = "LFO {number} slower";
pub(crate) const MSG_SHORT_SLOWER: &str = "B";
pub(crate) const MSG_SLOW_SPEED: &str = "LFO {number} slow speed";
pub(crate) const MSG_SHORT_SLOW_SPEED: &str = "Slow speed";
pub(crate) const MSG_SLOWER_SPEED: &str = "LFO {number} slower speed";
pub(crate) const MSG_SHORT_SLOWER_SPEED: &str = "Slower speed";
pub(crate) const MSG_SLOWEST_SPEED: &str = "LFO {number} slowest speed";
pub(crate) const MSG_SHORT_SLOWEST_SPEED: &str = "Slowest speed";
pub(crate) const MSG_SECONDS: &str = "{number} s";
pub(crate) const MSG_TENTH_MINUTES: &str = "{number:.1f} min";
pub(crate) const MSG_MINUTES: &str = "{number} min";
/// What a slot's types offer the Mod Matrix, after the slot's name: the LFO itself, named by its slot, and its rate;
/// a Snail's outputs and its weightings.
pub(crate) const MSG_SLOT_ITSELF: &str = "";
pub(crate) const MSG_RATE_OFFER: &str = "Rate";
pub(crate) const MSG_SLOW_X_OFFER: &str = "Slow X";
pub(crate) const MSG_SLOW_Y_OFFER: &str = "Slow Y";
pub(crate) const MSG_SLOW_Z_OFFER: &str = "Slow Z";
pub(crate) const MSG_SLOWER_X_OFFER: &str = "Slower X";
pub(crate) const MSG_SLOWER_Y_OFFER: &str = "Slower Y";
pub(crate) const MSG_SLOWER_Z_OFFER: &str = "Slower Z";
pub(crate) const MSG_SLOWEST_X_OFFER: &str = "Slowest X";
pub(crate) const MSG_SLOWEST_Y_OFFER: &str = "Slowest Y";
pub(crate) const MSG_SLOWEST_Z_OFFER: &str = "Slowest Z";
pub(crate) const MSG_SLOW_OFFER: &str = "A";
pub(crate) const MSG_SLOWER_OFFER: &str = "B";
