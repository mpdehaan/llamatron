// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Asheville.

use crate::constants::spec;
use crate::synth::constants::part_values;

pub(crate) const MSG_OSC1_HEADING: &str = "OSC 1";
pub(crate) const MSG_OSC2_HEADING: &str = "OSC 2";
pub(crate) const MSG_OSC3_HEADING: &str = "OSC 3";
pub(crate) static MSG_ASHEVILLE_MODEL_NAMES: &[(&str, &str)] =
    &[(spec::CLASSIC, "Classic"), (spec::CONTINUOUS, "Continuous")];
pub(crate) const MSG_CHARACTER: &str = "Character";
pub(crate) static MSG_ASHEVILLE_CHARACTER_NAMES: &[(&str, &str)] =
    &[(spec::WARM, "Warm"), (spec::COLD_START, "Cold Start"), (spec::WORN, "Worn")];
pub(crate) const MSG_OSC1_SPEED: &str = "Osc 1 speed";
/// The Speeds each of Asheville's oscillators offers, beside the words the file writes.
pub(crate) static MSG_ASHEVILLE_SPEED_NAMES: &[(&str, &str)] = &[
    (part_values::AUDIO, "Audio"),
    (spec::LOW, "Low"),
    (spec::MEDIUM, "Medium"),
    (spec::HIGH, "High"),
];
pub(crate) const MSG_OSC1_RATE: &str = "Osc 1 rate";
pub(crate) const MSG_OSC1_RANGE: &str = "Osc 1 range";
pub(crate) const MSG_SHORT_RANGE: &str = "Range";
pub(crate) const MSG_OSC1_WAVE: &str = "Osc 1 wave";
/// The waves Osc 1 and Osc 2 offer, and Osc 3's, beside the words the file writes.
pub(crate) static MSG_ASHEVILLE_WAVE_NAMES: &[(&str, &str)] = &[
    (spec::SINE, "Sine"),
    (spec::TRIANGLE, "Triangle"),
    (spec::SHARK, "Shark tooth"),
    (spec::SAW, "Saw"),
    (spec::SQUARE, "Square"),
    (spec::WIDE, "Wide pulse"),
    (spec::NARROW, "Narrow pulse"),
];
pub(crate) static MSG_ASHEVILLE_OSC3_WAVE_NAMES: &[(&str, &str)] = &[
    (spec::SINE, "Sine"),
    (spec::TRIANGLE, "Triangle"),
    (spec::REVERSE_SAW, "Reverse saw"),
    (spec::SAW, "Saw"),
    (spec::SQUARE, "Square"),
    (spec::WIDE, "Wide pulse"),
    (spec::NARROW, "Narrow pulse"),
];
pub(crate) const MSG_OSC1_SHAPE: &str = "Osc 1 shape";
pub(crate) const MSG_OSC1_TUNE: &str = "Osc 1 tune";
pub(crate) const MSG_ASHEVILLE_TUNE_UNIT: &str = "{number:+d} ct";
pub(crate) const MSG_SHORT_TUNE: &str = "Tune";
pub(crate) const MSG_OSC1_FINE: &str = "Osc 1 fine";
pub(crate) const MSG_OSC1_MIX: &str = "Osc 1 mix";
pub(crate) const MSG_SHORT_MIX: &str = "Mix";
pub(crate) const MSG_OSC1_SUB: &str = "Osc 1 sub";
pub(crate) const MSG_SHORT_SUB: &str = "Sub";
pub(crate) const MSG_OSC1_SUB_LEVEL: &str = "Osc 1 sub level";
pub(crate) const MSG_SHORT_SUB_LEVEL: &str = "Sub level";
pub(crate) const MSG_OSC1_ON: &str = "Osc 1 on";
pub(crate) const MSG_OSC2_SPEED: &str = "Osc 2 speed";
pub(crate) const MSG_OSC2_RATE: &str = "Osc 2 rate";
pub(crate) const MSG_OSC2_RANGE: &str = "Osc 2 range";
pub(crate) const MSG_OSC2_WAVE: &str = "Osc 2 wave";
pub(crate) const MSG_OSC2_SHAPE: &str = "Osc 2 shape";
pub(crate) const MSG_OSC2_TUNE: &str = "Osc 2 tune";
pub(crate) const MSG_OSC2_FINE: &str = "Osc 2 fine";
pub(crate) const MSG_OSC2_MIX: &str = "Osc 2 mix";
pub(crate) const MSG_OSC2_SUB: &str = "Osc 2 sub";
pub(crate) const MSG_OSC2_SUB_LEVEL: &str = "Osc 2 sub level";
pub(crate) const MSG_OSC2_ON: &str = "Osc 2 on";
pub(crate) const MSG_OSC3_SPEED: &str = "Osc 3 speed";
pub(crate) const MSG_OSC3_RATE: &str = "Osc 3 rate";
pub(crate) const MSG_OSC3_RANGE: &str = "Osc 3 range";
pub(crate) const MSG_OSC3_WAVE: &str = "Osc 3 wave";
pub(crate) const MSG_OSC3_SHAPE: &str = "Osc 3 shape";
pub(crate) const MSG_OSC3_TUNE: &str = "Osc 3 tune";
pub(crate) const MSG_OSC3_FINE: &str = "Osc 3 fine";
pub(crate) const MSG_OSC3_MIX: &str = "Osc 3 mix";
pub(crate) const MSG_OSC3_SUB: &str = "Osc 3 sub";
pub(crate) const MSG_OSC3_SUB_LEVEL: &str = "Osc 3 sub level";
pub(crate) const MSG_OSC3_ON: &str = "Osc 3 on";
pub(crate) const MSG_NOISE_LEVEL: &str = "Noise";
pub(crate) const MSG_RING: &str = "Ring";
pub(crate) const MSG_TUNE_SNAP: &str = "Snap";
pub(crate) const MSG_DRIFT: &str = "Drift";
pub(crate) const MSG_FEEDBACK_ON: &str = "Feedback";
pub(crate) const MSG_FEEDBACK: &str = "Feedback amount";
pub(crate) const MSG_ASHEVILLE_NAME: &str = "Asheville";
pub(crate) const MSG_OSC2_OFFER: &str = "Osc 2";
pub(crate) const MSG_OSC3_OFFER: &str = "Osc 3";
pub(crate) const MSG_OSC1_MIX_OFFER: &str = "Osc 1 / Mix";
pub(crate) const MSG_OSC2_PULSE_WIDTH_OFFER: &str = "Osc 2 / Pulse Width";
pub(crate) const MSG_OSC2_MIX_OFFER: &str = "Osc 2 / Mix";
pub(crate) const MSG_OSC3_PITCH_OFFER: &str = "Osc 3 / Pitch";
pub(crate) const MSG_OSC3_PULSE_WIDTH_OFFER: &str = "Osc 3 / Pulse Width";
pub(crate) const MSG_OSC3_DETUNE_OFFER: &str = "Osc 3 / Detune";
pub(crate) const MSG_OSC3_FINE_OFFER: &str = "Osc 3 / Fine";
pub(crate) const MSG_OSC3_MIX_OFFER: &str = "Osc 3 / Mix";

/// The presets' names.
pub(crate) const MSG_SAW_BASS_PRESET: &str = "Saw bass";
pub(crate) const MSG_SUB_BASS_PRESET: &str = "Sub bass";
pub(crate) const MSG_SAW_LEAD_PRESET: &str = "Saw lead";
pub(crate) const MSG_PULSE_LEAD_PRESET: &str = "Pulse lead";
pub(crate) const MSG_FIFTH_LEAD_PRESET: &str = "Fifth lead";
pub(crate) const MSG_PLUCK_PRESET: &str = "Pluck";
