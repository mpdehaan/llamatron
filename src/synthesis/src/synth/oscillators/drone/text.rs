// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Drone. Every label but Drone stands until the user names it.

use super::constants;

pub(crate) const MSG_DRONE_NAME: &str = "Drone";
pub(crate) const MSG_OSCILLATORS_HEADING: &str = "OSCILLATORS";
pub(crate) const MSG_SWARM_HEADING: &str = "SWARM";
pub(crate) const MSG_DIRT_HEADING: &str = "DIRT";
pub(crate) const MSG_TONE_HEADING: &str = "TONE";
pub(crate) const MSG_SWEEP_HEADING: &str = "SWEEP";
pub(crate) const MSG_PULSES_HEADING: &str = "PULSES";
pub(crate) const MSG_GLIDE: &str = "Glide";
pub(crate) const MSG_SHAPE1: &str = "Shape 1";
pub(crate) const MSG_SHAPE2: &str = "Shape 2";
pub(crate) const MSG_INTERVAL: &str = "Interval";
pub(crate) const MSG_DETUNE: &str = "Detune";
pub(crate) const MSG_BALANCE: &str = "Balance";
pub(crate) const MSG_PULL: &str = "Pull";
pub(crate) const MSG_VOICES: &str = "Voices";
pub(crate) const MSG_TUNING: &str = "Tuning";
pub(crate) const MSG_TANGLE: &str = "Tangle";
pub(crate) const MSG_LEAN: &str = "Lean";
pub(crate) const MSG_RASP: &str = "Rasp";
pub(crate) const MSG_DIRT_TYPE: &str = "Dirt type";
pub(crate) const MSG_DIRT: &str = "Dirt";
pub(crate) const MSG_BAND: &str = "Band";
pub(crate) const MSG_FREQ: &str = "Freq";
pub(crate) const MSG_RESO: &str = "Reso";
pub(crate) const MSG_HOWL: &str = "Howl";
pub(crate) const MSG_SPACING: &str = "Spacing";
pub(crate) const MSG_ENV_TIME: &str = "Env time";
pub(crate) const MSG_ENV_AMOUNT: &str = "Env amt";
pub(crate) const MSG_ENV_LEAN: &str = "Env Lean";
pub(crate) const MSG_SUB: &str = "Sub";
pub(crate) const MSG_SUB_OCTAVE: &str = "Sub octave";
pub(crate) const MSG_SPEED: &str = "Speed";
pub(crate) const MSG_SWEEP: &str = "Sweep";
pub(crate) const MSG_SWEEP_SHAPE: &str = "Shape";
pub(crate) const MSG_EVOLVE: &str = "Evolve";
pub(crate) const MSG_DRIFT: &str = "Drift";
pub(crate) const MSG_PULSES: &str = "Pulses";
pub(crate) const MSG_PULSE_AMOUNT: &str = "Pulse amt";
pub(crate) const MSG_SWELL: &str = "Swell";
pub(crate) const MSG_BITE: &str = "Bite";
pub(crate) const MSG_TALK: &str = "Talk";
pub(crate) const MSG_ACCENT: &str = "Accent";
/// A number of half steps and of cents, with its sign, and a spread of cents, which has none.
pub(crate) const MSG_SEMITONES: &str = "{number:+} st";
pub(crate) const MSG_CENTS: &str = "{number:+} ct";
pub(crate) const MSG_SPREAD_CENTS: &str = "{number} ct";
/// The choices, beside the words the file writes.
pub(crate) static MSG_SUB_OCTAVE_NAMES: &[(&str, &str)] =
    &[(constants::OCTAVE_DOWN, "-1 oct"), (constants::TWO_OCTAVES_DOWN, "-2 oct")];
pub(crate) static MSG_ACCENT_NAMES: &[(&str, &str)] = &[
    (constants::NO_ACCENT, "None"),
    (constants::SECOND, "Every 2nd"),
    (constants::THIRD, "Every 3rd"),
    (constants::FOURTH, "Every 4th"),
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
pub(crate) const MSG_SHAPE1_OFFER: &str = "Osc 1 / Shape";
pub(crate) const MSG_SHAPE2_OFFER: &str = "Osc 2 / Shape";
pub(crate) const MSG_BALANCE_OFFER: &str = "Osc / Balance";
pub(crate) const MSG_TANGLE_OFFER: &str = "Osc / Tangle";
pub(crate) const MSG_LEAN_OFFER: &str = "Osc / Lean";
pub(crate) const MSG_RASP_OFFER: &str = "Osc / Rasp";
pub(crate) const MSG_PULL_OFFER: &str = "Osc / Pull";
pub(crate) const MSG_DIRT_OFFER: &str = "Osc / Dirt";
pub(crate) const MSG_FREQ_OFFER: &str = "Osc / Freq";
pub(crate) const MSG_RESO_OFFER: &str = "Osc / Reso";
pub(crate) const MSG_HOWL_OFFER: &str = "Osc / Howl";
pub(crate) const MSG_SPACING_OFFER: &str = "Osc / Spacing";
pub(crate) const MSG_ENV_AMOUNT_OFFER: &str = "Osc / Env amt";
pub(crate) const MSG_ENV_LEAN_OFFER: &str = "Osc / Env Lean";
pub(crate) const MSG_SWEEP_OFFER: &str = "Osc / Sweep";
pub(crate) const MSG_SWEEP_SHAPE_OFFER: &str = "Osc / Sweep shape";
pub(crate) const MSG_EVOLVE_OFFER: &str = "Osc / Evolve";
pub(crate) const MSG_PULSE_AMOUNT_OFFER: &str = "Osc / Pulse amt";
pub(crate) const MSG_SWELL_OFFER: &str = "Osc / Swell";
pub(crate) const MSG_BITE_OFFER: &str = "Osc / Bite";
pub(crate) const MSG_TALK_OFFER: &str = "Osc / Talk";

/// The presets' names.
pub(crate) const MSG_DRONE_PRESET: &str = "Drone";
pub(crate) const MSG_CLEAN_DRONE_PRESET: &str = "Clean drone";
pub(crate) const MSG_ROUGH_DRONE_PRESET: &str = "Rough drone";
pub(crate) const MSG_LOW_DRONE_PRESET: &str = "Low drone";
pub(crate) const MSG_PULSING_DRONE_PRESET: &str = "Pulsing drone";
pub(crate) const MSG_TALKING_DRONE_PRESET: &str = "Talking drone";
pub(crate) const MSG_SLOW_DRONE_PRESET: &str = "Slow drone";
pub(crate) const MSG_CHORD_DRONE_PRESET: &str = "Chord drone";
/// Its picture of its motion, and the names of its curves.
pub(crate) const MSG_MOTION_PICTURE: &str = "Band";
pub(crate) const MSG_BAND_CURVE: &str = "Band";
pub(crate) const MSG_SECOND_BAND_CURVE: &str = "Second band";
pub(crate) const MSG_LOW_PASS_CURVE: &str = "Low-pass";
