// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Drone. Every label but Drone and DroneGate stands until the user names it.

use super::constants;

pub(crate) const MSG_DRONE_NAME: &str = "Drone";
pub(crate) const MSG_OSCILLATORS_HEADING: &str = "OSCILLATORS";
pub(crate) const MSG_SWARM_HEADING: &str = "SWARM";
pub(crate) const MSG_DIRT_HEADING: &str = "DIRT";
pub(crate) const MSG_TONE_HEADING: &str = "TONE";
pub(crate) const MSG_MOTION_HEADING: &str = "MOTION";
pub(crate) const MSG_GLIDE: &str = "Glide";
pub(crate) const MSG_GATE: &str = "DroneGate";
pub(crate) const MSG_OSC1_WAVE: &str = "Osc 1";
pub(crate) const MSG_OSC2_WAVE: &str = "Osc 2";
pub(crate) const MSG_INTERVAL: &str = "Interval";
pub(crate) const MSG_DETUNE: &str = "Detune";
pub(crate) const MSG_BALANCE: &str = "Balance";
pub(crate) const MSG_PULL: &str = "Pull";
pub(crate) const MSG_VOICES: &str = "Voices";
pub(crate) const MSG_TUNING: &str = "Tuning";
pub(crate) const MSG_CROSS_MOD: &str = "Cross mod";
pub(crate) const MSG_RASP: &str = "Rasp";
pub(crate) const MSG_DIRT_TYPE: &str = "Dirt type";
pub(crate) const MSG_DIRT: &str = "Dirt";
pub(crate) const MSG_BAND: &str = "Band";
pub(crate) const MSG_FREQ: &str = "Freq";
pub(crate) const MSG_RESO: &str = "Reso";
pub(crate) const MSG_HOWL: &str = "Howl";
pub(crate) const MSG_ENV_TIME: &str = "Env time";
pub(crate) const MSG_ENV_AMOUNT: &str = "Env amt";
pub(crate) const MSG_SUB: &str = "Sub";
pub(crate) const MSG_SUB_LEVEL: &str = "Sub level";
pub(crate) const MSG_SPEED: &str = "Speed";
pub(crate) const MSG_PULSE: &str = "Pulse";
pub(crate) const MSG_SWEEP: &str = "Sweep";
pub(crate) const MSG_PULSE_AMOUNT: &str = "Pulse amt";
pub(crate) const MSG_SLIDE: &str = "Slide";
pub(crate) const MSG_WANDER: &str = "Pitch drift";
pub(crate) const MSG_PARAMETER_DRIFT: &str = "Parameter drift";
/// A number of half steps and of cents, with its sign, and a spread of cents, which has none.
pub(crate) const MSG_SEMITONES: &str = "{number:+} st";
pub(crate) const MSG_CENTS: &str = "{number:+} ct";
pub(crate) const MSG_SPREAD_CENTS: &str = "{number} ct";
/// The choices, beside the words the file writes.
pub(crate) static MSG_MODE_NAMES: &[(&str, &str)] = &[(constants::DRONE, "Drone")];
pub(crate) static MSG_WAVE_NAMES: &[(&str, &str)] =
    &[(constants::SQUARE, "Square"), (constants::TRIANGLE, "Triangle"), (constants::SAW, "Saw")];
pub(crate) static MSG_SUB_NAMES: &[(&str, &str)] = &[
    (constants::OFF, "Off"),
    (constants::OCTAVE_DOWN, "-1 oct"),
    (constants::TWO_OCTAVES_DOWN, "-2 oct"),
];
pub(crate) static MSG_PULSE_NAMES: &[(&str, &str)] = &[
    (constants::TIMES_2, "x2"),
    (constants::TIMES_4, "x4"),
    (constants::TIMES_8, "x8"),
    (constants::TIMES_16, "x16"),
];
pub(crate) static MSG_TUNING_NAMES: &[(&str, &str)] = &[
    (constants::UNISON, "Unison"),
    (constants::OCTAVES, "Octaves"),
    (constants::FIFTHS, "Fifths"),
    (constants::JUST, "Just"),
];
pub(crate) static MSG_DIRT_TYPE_NAMES: &[(&str, &str)] =
    &[(constants::SMOOTH, "Smooth"), (constants::HARD, "Hard"), (constants::RASPY, "Rasp")];
pub(crate) static MSG_BAND_NAMES: &[(&str, &str)] =
    &[(constants::GROWL, "Growl"), (constants::CLEAN, "Clean")];
/// What the type offers the Mod Matrix to move, as its Moves picker names it.
pub(crate) const MSG_DETUNE_OFFER: &str = "Osc / Detune";
pub(crate) const MSG_BALANCE_OFFER: &str = "Osc / Balance";
pub(crate) const MSG_PULL_OFFER: &str = "Osc / Pull";
pub(crate) const MSG_DIRT_OFFER: &str = "Osc / Dirt";
pub(crate) const MSG_FREQ_OFFER: &str = "Osc / Freq";
pub(crate) const MSG_RESO_OFFER: &str = "Osc / Reso";
pub(crate) const MSG_HOWL_OFFER: &str = "Osc / Howl";
pub(crate) const MSG_ENV_AMOUNT_OFFER: &str = "Osc / Env amt";
pub(crate) const MSG_SUB_LEVEL_OFFER: &str = "Osc / Sub level";
pub(crate) const MSG_SWEEP_OFFER: &str = "Osc / Sweep";
pub(crate) const MSG_PULSE_AMOUNT_OFFER: &str = "Osc / Pulse amt";
pub(crate) const MSG_SLIDE_OFFER: &str = "Osc / Slide";
pub(crate) const MSG_WANDER_OFFER: &str = "Osc / Pitch drift";
