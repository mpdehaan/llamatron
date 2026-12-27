// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the Modulators slots show: each setting's label, filled with its slot's number, its short label beside
//! it, and the names of the choices beside the words the file writes, where several types share them; each type's own
//! are in its folder.

use llamatron_math::Rational;

use crate::constants::spec;

/// The LFO's picture.
pub(crate) const MSG_CYCLES_PICTURE: &str = "Movement";
/// Why a slot with no modulator has no picture.
pub(crate) const MSG_NO_MODULATOR_DRAWN: &str = "With no modulator the slot moves nothing.";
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
/// The divisions of the beat shorter than a bar a Tempo LFO's cycle lasts, each its length in whole notes beside its
/// name, longest first: a note value, dotted (half as long again) or a triplet (two thirds as long), from a half note
/// down to a sixty-fourth.
pub(crate) static MSG_DIVISION_NAMES: &[(Rational, &str)] = &[
    (Rational::from_lowest_terms(1, 2), "1/2"),
    (Rational::from_lowest_terms(3, 4), "1/2 dotted"),
    (Rational::from_lowest_terms(1, 3), "1/2 triplet"),
    (Rational::from_lowest_terms(1, 4), "1/4"),
    (Rational::from_lowest_terms(3, 8), "1/4 dotted"),
    (Rational::from_lowest_terms(1, 6), "1/4 triplet"),
    (Rational::from_lowest_terms(1, 8), "1/8"),
    (Rational::from_lowest_terms(3, 16), "1/8 dotted"),
    (Rational::from_lowest_terms(1, 12), "1/8 triplet"),
    (Rational::from_lowest_terms(1, 16), "1/16"),
    (Rational::from_lowest_terms(3, 32), "1/16 dotted"),
    (Rational::from_lowest_terms(1, 24), "1/16 triplet"),
    (Rational::from_lowest_terms(1, 32), "1/32"),
    (Rational::from_lowest_terms(3, 64), "1/32 dotted"),
    (Rational::from_lowest_terms(1, 48), "1/32 triplet"),
    (Rational::from_lowest_terms(1, 64), "1/64"),
    (Rational::from_lowest_terms(3, 128), "1/64 dotted"),
    (Rational::from_lowest_terms(1, 96), "1/64 triplet"),
];
pub(crate) const MSG_SLOW: &str = "LFO {number} slow";
