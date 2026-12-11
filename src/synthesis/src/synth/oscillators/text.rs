// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the oscillators show: each setting's name, the names of the choices, the units and each type's name.

use crate::constants::file_format::{ChipDirection, DutyWords};
use crate::constants::spec;
use crate::synth::constants::part_values;

pub const MSG_OSC1_HEADING: &str = "OSC 1";
pub const MSG_OSC2_HEADING: &str = "OSC 2";
pub const MSG_OSC3_HEADING: &str = "OSC 3";
pub const MSG_DETUNE: &str = "Detune";
pub const MSG_DETUNE_UNIT: &str = "{number:+d} c";
pub const MSG_FINE: &str = "Fine";
pub const MSG_OSCILLATORS: &str = "Oscillators";
pub const MSG_BASIC_NAME: &str = "Basic";
pub const MSG_MODEL: &str = "Model";
pub static MSG_ASHEVILLE_MODEL_NAMES: &[(&str, &str)] =
    &[(spec::CLASSIC, "Classic"), (spec::CONTINUOUS, "Continuous")];
pub const MSG_CHARACTER: &str = "Character";
pub static MSG_ASHEVILLE_CHARACTER_NAMES: &[(&str, &str)] =
    &[(spec::WARM, "Warm"), (spec::COLD_START, "Cold Start"), (spec::WORN, "Worn")];
pub const MSG_OSC1_SPEED: &str = "Osc 1 speed";
/// The Speeds each of Asheville's oscillators offers, beside the words the file writes.
pub static MSG_ASHEVILLE_SPEED_NAMES: &[(&str, &str)] = &[
    (part_values::AUDIO, "Audio"),
    (spec::LOW, "Low"),
    (spec::MEDIUM, "Medium"),
    (spec::HIGH, "High"),
];
pub const MSG_SHORT_SPEED: &str = "Speed";
pub const MSG_OSC1_RATE: &str = "Osc 1 rate";
pub const MSG_SHORT_RATE: &str = "Rate";
pub const MSG_OSC1_RANGE: &str = "Osc 1 range";
pub const MSG_SHORT_RANGE: &str = "Range";
pub const MSG_OSC1_WAVE: &str = "Osc 1 wave";
/// The waves Osc 1 and Osc 2 offer, and Osc 3's, beside the words the file writes.
pub static MSG_ASHEVILLE_WAVE_NAMES: &[(&str, &str)] = &[
    (spec::TRIANGLE, "Triangle"),
    (spec::SHARK, "Shark tooth"),
    (spec::SAW, "Saw"),
    (spec::SQUARE, "Square"),
    (spec::WIDE, "Wide pulse"),
    (spec::NARROW, "Narrow pulse"),
];
pub static MSG_ASHEVILLE_OSC3_WAVE_NAMES: &[(&str, &str)] = &[
    (spec::TRIANGLE, "Triangle"),
    (spec::REVERSE_SAW, "Reverse saw"),
    (spec::SAW, "Saw"),
    (spec::SQUARE, "Square"),
    (spec::WIDE, "Wide pulse"),
    (spec::NARROW, "Narrow pulse"),
];
pub const MSG_SHORT_WAVE: &str = "Wave";
pub const MSG_OSC1_SHAPE: &str = "Osc 1 shape";
pub const MSG_SHORT_SHAPE: &str = "Shape";
pub const MSG_OSC1_TUNE: &str = "Osc 1 tune";
pub const MSG_ASHEVILLE_TUNE_UNIT: &str = "{number:+d} ct";
pub const MSG_SHORT_TUNE: &str = "Tune";
pub const MSG_OSC1_FINE: &str = "Osc 1 fine";
pub const MSG_SHORT_FINE: &str = "Fine";
pub const MSG_OSC1_MIX: &str = "Osc 1 mix";
pub const MSG_SHORT_MIX: &str = "Mix";
pub const MSG_OSC1_SUB: &str = "Osc 1 sub";
pub const MSG_SHORT_SUB: &str = "Sub";
pub const MSG_OSC1_ON: &str = "Osc 1 on";
pub const MSG_SHORT_ON: &str = "On";
pub const MSG_OSC2_SPEED: &str = "Osc 2 speed";
pub const MSG_OSC2_RATE: &str = "Osc 2 rate";
pub const MSG_OSC2_RANGE: &str = "Osc 2 range";
pub const MSG_OSC2_WAVE: &str = "Osc 2 wave";
pub const MSG_OSC2_SHAPE: &str = "Osc 2 shape";
pub const MSG_OSC2_TUNE: &str = "Osc 2 tune";
pub const MSG_OSC2_FINE: &str = "Osc 2 fine";
pub const MSG_OSC2_MIX: &str = "Osc 2 mix";
pub const MSG_OSC2_SUB: &str = "Osc 2 sub";
pub const MSG_OSC2_ON: &str = "Osc 2 on";
pub const MSG_OSC3_SPEED: &str = "Osc 3 speed";
pub const MSG_OSC3_RATE: &str = "Osc 3 rate";
pub const MSG_OSC3_RANGE: &str = "Osc 3 range";
pub const MSG_OSC3_WAVE: &str = "Osc 3 wave";
pub const MSG_OSC3_SHAPE: &str = "Osc 3 shape";
pub const MSG_OSC3_TUNE: &str = "Osc 3 tune";
pub const MSG_OSC3_FINE: &str = "Osc 3 fine";
pub const MSG_OSC3_MIX: &str = "Osc 3 mix";
pub const MSG_OSC3_SUB: &str = "Osc 3 sub";
pub const MSG_OSC3_ON: &str = "Osc 3 on";
pub const MSG_NOISE_LEVEL: &str = "Noise";
pub const MSG_RING: &str = "Ring";
pub const MSG_TUNE_SNAP: &str = "Snap";
pub const MSG_DRIFT: &str = "Drift";
pub const MSG_FEEDBACK_ON: &str = "Feedback";
pub const MSG_FEEDBACK: &str = "Feedback amount";
pub const MSG_ASHEVILLE_NAME: &str = "Asheville";
pub const MSG_WAVE: &str = "Wave";
pub static MSG_SID_WAVE_NAMES: &[(&str, &str)] = &[
    (spec::TRIANGLE, "Triangle"),
    (spec::SAW, "Saw"),
    (spec::PULSE, "Pulse"),
    (spec::NOISE, "Noise"),
];
pub const MSG_PULSE_WIDTH: &str = "Pulse width";
pub const MSG_RING_ON: &str = "Ring";
pub const MSG_SYNC_ON: &str = "Sync";
pub const MSG_INTERVAL: &str = "Interval";
pub const MSG_ARPEGGIO: &str = "Arpeggio";
pub const MSG_SID_NAME: &str = "SID";
pub const MSG_CHIP_VOICE: &str = "Voice";
pub static MSG_POCKET_CHIP_VOICE_NAMES: &[(&str, &str)] =
    &[(spec::PULSE, "Pulse"), (spec::WAVE, "Wave"), (spec::NOISE, "Noise")];
pub const MSG_DUTY: &str = "Duty";
pub const MSG_POCKET_DUTY_NAMES: [&str; 4] = ["12.5%", "25%", "50%", "75%"];
/// The chips' duties, noises and sweep directions, beside the words the file writes.
pub static MSG_DUTY_NAMES: &[(&str, &str)] = &[
    (DutyWords::EIGHTH, "12.5%"),
    (DutyWords::QUARTER, "25%"),
    (DutyWords::HALF, "50%"),
    (DutyWords::THREE_QUARTERS, "75%"),
];
pub static MSG_NOISE_NAMES: &[(&str, &str)] = &[(spec::LONG, "Long"), (spec::SHORT, "Short")];
pub static MSG_SWEEP_DIRECTION_NAMES: &[(&str, &str)] =
    &[(ChipDirection::DOWN, "Down"), (ChipDirection::UP, "Up")];
pub const MSG_WAVE_SHAPE: &str = "Wave shape";
pub static MSG_POCKET_WAVE_SHAPE_NAMES: &[(&str, &str)] = &[
    (spec::TRIANGLE, "Triangle"),
    (spec::SAW, "Saw"),
    (spec::SQUARE, "Square"),
    (spec::SINE, "Sine"),
    (spec::ORGAN, "Organ"),
];
pub const MSG_NOISE: &str = "Noise";
pub const MSG_POCKET_NOISE_NAMES: [&str; 2] = ["Long", "Short"];
pub const MSG_SWEEP_PACE: &str = "Sweep pace";
pub const MSG_SWEEP_DIRECTION: &str = "Sweep goes";
pub const MSG_POCKET_SWEEP_DIRECTION_NAMES: [&str; 2] = ["Down", "Up"];
pub const MSG_SWEEP_STEP: &str = "Sweep step";
pub const MSG_POCKET_NAME: &str = "Pocket";
pub const MSG_ACID_WAVE: &str = "Wave";
pub static MSG_ACID_ACID_WAVE_NAMES: &[(&str, &str)] =
    &[(spec::SAW, "Saw"), (spec::SQUARE, "Square")];
pub const MSG_TUNING: &str = "Tuning";
pub const MSG_ACID_NAME: &str = "Oh3";
pub const MSG_MACHINE: &str = "Machine";
/// A drum's machines and each machine's models, beside the words the file writes, in their pickers' order.
pub static MSG_DRUM_MACHINE_NAMES: &[(&str, &str)] = &[
    (spec::CLAP, "Clap"),
    (spec::COWBELL, "Cowbell"),
    (spec::HATS, "Hats"),
    (spec::KARPLUS, "Karplus"),
    (spec::KICK, "Kick"),
    (spec::RIM, "Rim"),
    (spec::SNARE, "Snare"),
    (spec::TOM, "Tom"),
];
pub static MSG_KICK_MODEL_NAMES: &[(&str, &str)] =
    &[(spec::SINE, "Sine"), (spec::HARD, "Hard"), (spec::HELD, "Held"), (spec::MORPH, "Morph")];
pub static MSG_SNARE_MODEL_NAMES: &[(&str, &str)] =
    &[(spec::CLASSIC, "Classic"), (spec::GATED, "Gated")];
pub static MSG_CLAP_MODEL_NAMES: &[(&str, &str)] = &[(spec::LOOSE, "Loose"), (spec::EVEN, "Even")];
pub static MSG_RIM_MODEL_NAMES: &[(&str, &str)] =
    &[(spec::PLAIN, "Plain"), (spec::CLIPPED, "Clipped")];
pub static MSG_TOM_MODEL_NAMES: &[(&str, &str)] =
    &[(spec::SKIN, "Skin"), (spec::TRIANGLE, "Triangle")];
pub const MSG_CHOKE: &str = "Choke";
pub const MSG_OVERLAP: &str = "Overlap";
pub const MSG_KNOBS: &str = "Knobs";
pub const MSG_DRUM_NAME: &str = "MechaDrum (Voice)";
pub const MSG_KIT_NAME: &str = "MechaDrum (Kit)";
pub const MSG_KIT_VOICES_HEADING: &str = "VOICES";
pub const MSG_KIT_MIX_HEADING: &str = "MIX";
pub const MSG_LEVEL: &str = "Level";
pub const MSG_PAN: &str = "Pan";
pub const MSG_PAN_UNIT: &str = "{number:+d}";
pub const MSG_NOTE: &str = "Note";
pub const MSG_GRAIN: &str = "Grain";
/// Basic's oscillators: each one's heading and labels, filled with its number, their short labels, and the names of
/// its waves.
pub const MSG_OSCILLATOR_HEADING: &str = "OSC {number}";
pub const MSG_OSCILLATOR_DETUNE: &str = "OSC {number} detune";
pub const MSG_OSCILLATOR_FINE: &str = "OSC {number} fine";
pub const MSG_OSCILLATOR_LEVEL: &str = "OSC {number} level";
pub const MSG_SHORT_DETUNE: &str = "Detune";
pub const MSG_SHORT_LEVEL: &str = "Level";
pub const MSG_CENTS: &str = "{number:+d} c";
pub const MSG_WAVEFORM_NAMES: [&str; 6] = ["Off", "Square", "Saw", "Sine", "Triangle", "Pulse"];
/// A drum's knobs, each a gauge under its label.
pub const MSG_KNOB_LABELS: [&str; 5] = ["Pitch", "Decay", "Color", "Shape", "Sweep"];
