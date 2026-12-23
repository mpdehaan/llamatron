// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the Modulators slots show: each setting's label, filled with its slot's number, its short label beside
//! it, and the names of the choices beside the words the file writes, where several types share them; each type's own
//! are in its folder.

use crate::constants::spec;

/// The LFO's picture, and why a Snail has none.
pub(crate) const MSG_CYCLES_PICTURE: &str = "Movement";
pub(crate) const MSG_SNAIL_AS_VALUES: &str = "A Snail is shown by the values of its settings.";
pub(crate) const MSG_ON: &str = "LFO {number} on";
pub(crate) const MSG_SINE: &str = "Sine";
pub(crate) const MSG_TRIANGLE: &str = "Triangle";
pub(crate) const MSG_SAW_UP: &str = "Saw up";
pub(crate) const MSG_SAW_DOWN: &str = "Saw down";
pub(crate) const MSG_SQUARE: &str = "Square";
pub(crate) const MSG_SAMPLE_AND_HOLD: &str = "Sample & Hold";
pub(crate) const MSG_SMOOTH_RANDOM: &str = "Smooth random";
/// The Speeds, slowest first, as their picker lists them.
pub(crate) static MSG_SPEED_NAMES: &[(&str, &str)] = &[
    (spec::LOW, "Low"),
    (spec::MEDIUM, "Medium"),
    (spec::HIGH, "High"),
    (spec::VERY_HIGH, "Very High"),
];
/// The short label a Rate, a Ratio and a Division all show, standing in one place.
/// An LFO's Rate, Ratio and Key: here, where the instrument page's tests can read them.
pub const MSG_RATE: &str = "LFO {number} rate";
pub const MSG_RATIO: &str = "LFO {number} ratio";
pub const MSG_KEY: &str = "LFO {number} key";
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
pub(crate) const MSG_SLOW: &str = "LFO {number} slow";
