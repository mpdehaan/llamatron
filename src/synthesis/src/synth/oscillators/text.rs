// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the oscillators show: each setting's name, the names of the choices, the units and each type's name.

use crate::constants::file_format::{ChipDirection, DutyWords};
use crate::constants::spec;
use crate::synth::constants::part_values;

pub(crate) const MSG_OSC1_HEADING: &str = "OSC 1";
pub(crate) const MSG_OSC2_HEADING: &str = "OSC 2";
pub(crate) const MSG_OSC3_HEADING: &str = "OSC 3";
pub(crate) const MSG_DETUNE: &str = "Detune";
pub(crate) const MSG_DETUNE_UNIT: &str = "{number:+d} c";
pub(crate) const MSG_FINE: &str = "Fine";
pub(crate) const MSG_BASIC_NAME: &str = "Basic";
pub(crate) const MSG_MODEL: &str = "Model";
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
pub(crate) const MSG_SHORT_SPEED: &str = "Speed";
pub(crate) const MSG_OSC1_RATE: &str = "Osc 1 rate";
pub(crate) const MSG_SHORT_RATE: &str = "Rate";
pub(crate) const MSG_OSC1_RANGE: &str = "Osc 1 range";
pub(crate) const MSG_SHORT_RANGE: &str = "Range";
pub(crate) const MSG_OSC1_WAVE: &str = "Osc 1 wave";
/// The waves Osc 1 and Osc 2 offer, and Osc 3's, beside the words the file writes.
pub(crate) static MSG_ASHEVILLE_WAVE_NAMES: &[(&str, &str)] = &[
    (spec::TRIANGLE, "Triangle"),
    (spec::SHARK, "Shark tooth"),
    (spec::SAW, "Saw"),
    (spec::SQUARE, "Square"),
    (spec::WIDE, "Wide pulse"),
    (spec::NARROW, "Narrow pulse"),
];
pub(crate) static MSG_ASHEVILLE_OSC3_WAVE_NAMES: &[(&str, &str)] = &[
    (spec::TRIANGLE, "Triangle"),
    (spec::REVERSE_SAW, "Reverse saw"),
    (spec::SAW, "Saw"),
    (spec::SQUARE, "Square"),
    (spec::WIDE, "Wide pulse"),
    (spec::NARROW, "Narrow pulse"),
];
pub(crate) const MSG_SHORT_WAVE: &str = "Wave";
pub(crate) const MSG_OSC1_SHAPE: &str = "Osc 1 shape";
pub(crate) const MSG_SHORT_SHAPE: &str = "Shape";
pub(crate) const MSG_OSC1_TUNE: &str = "Osc 1 tune";
pub(crate) const MSG_ASHEVILLE_TUNE_UNIT: &str = "{number:+d} ct";
pub(crate) const MSG_SHORT_TUNE: &str = "Tune";
pub(crate) const MSG_OSC1_FINE: &str = "Osc 1 fine";
pub(crate) const MSG_SHORT_FINE: &str = "Fine";
pub(crate) const MSG_OSC1_MIX: &str = "Osc 1 mix";
pub(crate) const MSG_SHORT_MIX: &str = "Mix";
pub(crate) const MSG_OSC1_SUB: &str = "Osc 1 sub";
pub(crate) const MSG_SHORT_SUB: &str = "Sub";
pub(crate) const MSG_OSC1_ON: &str = "Osc 1 on";
pub(crate) const MSG_SHORT_ON: &str = "On";
pub(crate) const MSG_OSC2_SPEED: &str = "Osc 2 speed";
pub(crate) const MSG_OSC2_RATE: &str = "Osc 2 rate";
pub(crate) const MSG_OSC2_RANGE: &str = "Osc 2 range";
pub(crate) const MSG_OSC2_WAVE: &str = "Osc 2 wave";
pub(crate) const MSG_OSC2_SHAPE: &str = "Osc 2 shape";
pub(crate) const MSG_OSC2_TUNE: &str = "Osc 2 tune";
pub(crate) const MSG_OSC2_FINE: &str = "Osc 2 fine";
pub(crate) const MSG_OSC2_MIX: &str = "Osc 2 mix";
pub(crate) const MSG_OSC2_SUB: &str = "Osc 2 sub";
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
pub(crate) const MSG_OSC3_ON: &str = "Osc 3 on";
pub(crate) const MSG_NOISE_LEVEL: &str = "Noise";
pub(crate) const MSG_RING: &str = "Ring";
pub(crate) const MSG_TUNE_SNAP: &str = "Snap";
pub(crate) const MSG_DRIFT: &str = "Drift";
pub(crate) const MSG_FEEDBACK_ON: &str = "Feedback";
pub(crate) const MSG_FEEDBACK: &str = "Feedback amount";
pub(crate) const MSG_ASHEVILLE_NAME: &str = "Asheville";
pub(crate) const MSG_WAVE: &str = "Wave";
pub(crate) static MSG_SID_WAVE_NAMES: &[(&str, &str)] = &[
    (spec::TRIANGLE, "Triangle"),
    (spec::SAW, "Saw"),
    (spec::PULSE, "Pulse"),
    (spec::NOISE, "Noise"),
];
pub(crate) const MSG_PULSE_WIDTH: &str = "Pulse width";
pub(crate) const MSG_RING_ON: &str = "Ring";
pub(crate) const MSG_SYNC_ON: &str = "Sync";
pub(crate) const MSG_INTERVAL: &str = "Interval";
pub(crate) const MSG_ARPEGGIO: &str = "Arpeggio";
pub(crate) const MSG_SID_NAME: &str = "SID";
pub(crate) const MSG_CHIP_VOICE: &str = "Voice";
pub(crate) static MSG_POCKET_CHIP_VOICE_NAMES: &[(&str, &str)] =
    &[(spec::PULSE, "Pulse"), (spec::WAVE, "Wave"), (spec::NOISE, "Noise")];
pub(crate) const MSG_DUTY: &str = "Duty";
/// The chips' duties, noises and sweep directions, beside the words the file writes.
pub(crate) static MSG_DUTY_NAMES: &[(&str, &str)] = &[
    (DutyWords::EIGHTH, "12.5%"),
    (DutyWords::QUARTER, "25%"),
    (DutyWords::HALF, "50%"),
    (DutyWords::THREE_QUARTERS, "75%"),
];
pub(crate) static MSG_NOISE_NAMES: &[(&str, &str)] =
    &[(spec::LONG, "Long"), (spec::SHORT, "Short")];
pub(crate) static MSG_SWEEP_DIRECTION_NAMES: &[(&str, &str)] =
    &[(ChipDirection::DOWN, "Down"), (ChipDirection::UP, "Up")];
pub(crate) const MSG_WAVE_SHAPE: &str = "Wave shape";
pub(crate) static MSG_POCKET_WAVE_SHAPE_NAMES: &[(&str, &str)] = &[
    (spec::TRIANGLE, "Triangle"),
    (spec::SAW, "Saw"),
    (spec::SQUARE, "Square"),
    (spec::SINE, "Sine"),
    (spec::ORGAN, "Organ"),
];
pub(crate) const MSG_NOISE: &str = "Noise";
pub(crate) const MSG_SWEEP_PACE: &str = "Sweep pace";
pub(crate) const MSG_SWEEP_DIRECTION: &str = "Sweep goes";
pub(crate) const MSG_SWEEP_STEP: &str = "Sweep step";
pub(crate) const MSG_POCKET_NAME: &str = "Pocket";
pub(crate) const MSG_ACID_WAVE: &str = "Wave";
pub(crate) static MSG_ACID_ACID_WAVE_NAMES: &[(&str, &str)] =
    &[(spec::SAW, "Saw"), (spec::SQUARE, "Square")];
pub(crate) const MSG_TUNING: &str = "Tuning";
pub(crate) const MSG_ACID_NAME: &str = "Oh3";
pub(crate) const MSG_MACHINE: &str = "Machine";
/// A drum's machines and each machine's models.
pub(crate) const MSG_MACHINE_CLAP: &str = "Clap";
pub(crate) const MSG_MACHINE_COWBELL: &str = "Cowbell";
pub(crate) const MSG_MACHINE_HATS: &str = "Hats";
pub(crate) const MSG_MACHINE_KARPLUS: &str = "Karplus";
pub(crate) const MSG_MACHINE_KICK: &str = "Kick";
pub(crate) const MSG_MACHINE_RIM: &str = "Rim";
pub(crate) const MSG_MACHINE_SNARE: &str = "Snare";
pub(crate) const MSG_MACHINE_TOM: &str = "Tom";
pub(crate) const MSG_MODEL_SINE: &str = "Sine";
pub(crate) const MSG_MODEL_HARD: &str = "Hard";
pub(crate) const MSG_MODEL_HELD: &str = "Held";
pub(crate) const MSG_MODEL_MORPH: &str = "Morph";
pub(crate) const MSG_MODEL_CLASSIC: &str = "Classic";
pub(crate) const MSG_MODEL_GATED: &str = "Gated";
pub(crate) const MSG_MODEL_LOOSE: &str = "Loose";
pub(crate) const MSG_MODEL_EVEN: &str = "Even";
pub(crate) const MSG_MODEL_PLAIN: &str = "Plain";
pub(crate) const MSG_MODEL_CLIPPED: &str = "Clipped";
pub(crate) const MSG_MODEL_SKIN: &str = "Skin";
pub(crate) const MSG_MODEL_TRIANGLE: &str = "Triangle";
pub(crate) const MSG_CHOKE: &str = "Choke";
pub(crate) const MSG_OVERLAP: &str = "Overlap";
pub(crate) const MSG_KNOBS: &str = "Knobs";
pub(crate) const MSG_DRUM_NAME: &str = "MechaDrum (Voice)";
pub(crate) const MSG_KIT_NAME: &str = "MechaDrum (Kit)";
pub(crate) const MSG_KIT_VOICES_HEADING: &str = "VOICES";
pub(crate) const MSG_KIT_MIX_HEADING: &str = "MIX";
pub const MSG_LEVEL: &str = "Level";
pub(crate) const MSG_PAN: &str = "Pan";
pub(crate) const MSG_PAN_UNIT: &str = "{number:+d}";
pub const MSG_NOTE: &str = "Note";
pub(crate) const MSG_GRAIN: &str = "Grain";
/// Basic's oscillators: each one's heading and labels, filled with its number, their short labels, and the names of
/// its waves.
pub const MSG_OSCILLATOR_HEADING: &str = "OSC {number}";
pub(crate) const MSG_OSCILLATOR_DETUNE: &str = "OSC {number} detune";
pub(crate) const MSG_OSCILLATOR_FINE: &str = "OSC {number} fine";
pub(crate) const MSG_OSCILLATOR_LEVEL: &str = "OSC {number} level";
pub(crate) const MSG_SHORT_DETUNE: &str = "Detune";
pub(crate) const MSG_SHORT_LEVEL: &str = "Level";
pub(crate) static MSG_WAVEFORM_NAMES: &[(&str, &str)] = &[
    (spec::OFF, "Off"),
    (spec::SQUARE, "Square"),
    (spec::SAW, "Saw"),
    (spec::SINE, "Sine"),
    (spec::TRIANGLE, "Triangle"),
    (spec::PULSE, "Pulse"),
];
/// A drum's knobs, each a gauge under its label.
pub(crate) const MSG_KNOB_LABELS: [&str; 5] = ["Pitch", "Decay", "Color", "Shape", "Sweep"];
/// What the oscillator types offer the Mod Matrix, as its pickers name them: the voice's oscillator and each of
/// Asheville's, to read; what the types move, of the voice's oscillator and each of Asheville's.
pub(crate) const MSG_OSC1_OFFER: &str = "Osc 1";
pub(crate) const MSG_OSC2_OFFER: &str = "Osc 2";
pub(crate) const MSG_OSC3_OFFER: &str = "Osc 3";
pub(crate) const MSG_OSC_OFFER: &str = MSG_OSC1_OFFER;
pub(crate) const MSG_PITCH_OFFER: &str = "Osc / Pitch";
pub(crate) const MSG_PULSE_WIDTH_OFFER: &str = "Osc / Pulse Width";
pub(crate) const MSG_DETUNE_OFFER: &str = "Osc / Detune";
pub(crate) const MSG_FINE_OFFER: &str = "Osc / Fine";
pub(crate) const MSG_INTERVAL_OFFER: &str = "Osc / Interval";
pub(crate) const MSG_LEVEL_OFFER: &str = "Osc / Level";
pub(crate) const MSG_GRAIN_OFFER: &str = "Osc / Grain";
pub(crate) const MSG_SPREAD_OFFER: &str = "Osc / Spread";
pub(crate) const MSG_OSC1_PITCH_OFFER: &str = "Osc 1 / Pitch";
pub(crate) const MSG_OSC1_PULSE_WIDTH_OFFER: &str = "Osc 1 / Pulse Width";
pub(crate) const MSG_OSC1_DETUNE_OFFER: &str = "Osc 1 / Detune";
pub(crate) const MSG_OSC1_FINE_OFFER: &str = "Osc 1 / Fine";
pub(crate) const MSG_OSC1_MIX_OFFER: &str = "Osc 1 / Mix";
pub(crate) const MSG_OSC2_PITCH_OFFER: &str = "Osc 2 / Pitch";
pub(crate) const MSG_OSC2_PULSE_WIDTH_OFFER: &str = "Osc 2 / Pulse Width";
pub(crate) const MSG_OSC2_DETUNE_OFFER: &str = "Osc 2 / Detune";
pub(crate) const MSG_OSC2_FINE_OFFER: &str = "Osc 2 / Fine";
pub(crate) const MSG_OSC2_MIX_OFFER: &str = "Osc 2 / Mix";
pub(crate) const MSG_OSC3_PITCH_OFFER: &str = "Osc 3 / Pitch";
pub(crate) const MSG_OSC3_PULSE_WIDTH_OFFER: &str = "Osc 3 / Pulse Width";
pub(crate) const MSG_OSC3_DETUNE_OFFER: &str = "Osc 3 / Detune";
pub(crate) const MSG_OSC3_FINE_OFFER: &str = "Osc 3 / Fine";
pub(crate) const MSG_OSC3_MIX_OFFER: &str = "Osc 3 / Mix";
