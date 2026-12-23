// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts several oscillators share, and those the oscillators' own code shows; each type's own are in its folder.

use crate::constants::file_format::{ChipDirection, DutyWords};
use crate::constants::spec;

pub(crate) const MSG_DETUNE: &str = "Detune";
pub(crate) const MSG_DETUNE_UNIT: &str = "{number:+d} c";
pub(crate) const MSG_FINE: &str = "Fine";
pub(crate) const MSG_MODEL: &str = "Model";
pub(crate) const MSG_SHORT_WAVE: &str = "Wave";
pub(crate) const MSG_SHORT_FINE: &str = "Fine";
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
pub(crate) const MSG_NOISE: &str = "Noise";
pub(crate) const MSG_MACHINE: &str = "Machine";
pub(crate) const MSG_CHOKE: &str = "Choke";
/// A Choke as its picker shows it: no group, or one of the groups.
pub(crate) const MSG_CHOKE_NONE: &str = "none";
pub(crate) const MSG_CHOKE_GROUP: &str = "group {number}";
pub(crate) const MSG_OVERLAP: &str = "Overlap";
pub(crate) const MSG_KNOBS: &str = "Knobs";
pub(crate) const MSG_GRAIN: &str = "Grain";
/// A drum's knobs, each a gauge under its label.
pub(crate) const MSG_KNOB_LABELS: [&str; 5] = ["Pitch", "Decay", "Color", "Shape", "Sweep"];
/// What several oscillator types offer the Mod Matrix, as its pickers name them: all of the voice's oscillators
/// together, to read, and what is moved of all of them at once.
pub(crate) const MSG_OSC_OFFER: &str = "Osc (All)";
pub(crate) const MSG_PITCH_OFFER: &str = "Osc (All) / Pitch";
pub(crate) const MSG_DETUNE_OFFER: &str = "Osc (All) / Detune";
pub(crate) const MSG_FINE_OFFER: &str = "Osc (All) / Fine";
pub(crate) const MSG_PULSE_WIDTH_OFFER: &str = "Osc (All) / Pulse Width";
/// One oscillator alone, by its number, to read or to move.
pub(crate) const MSG_OSC1_OFFER: &str = "Osc 1";
pub(crate) const MSG_OSC1_PITCH_OFFER: &str = "Osc 1 / Pitch";
pub(crate) const MSG_OSC1_DETUNE_OFFER: &str = "Osc 1 / Detune";
pub(crate) const MSG_OSC1_FINE_OFFER: &str = "Osc 1 / Fine";
pub(crate) const MSG_OSC1_PULSE_WIDTH_OFFER: &str = "Osc 1 / Pulse Width";
pub(crate) const MSG_OSC1_LEVEL_OFFER: &str = "Osc 1 / Level";
pub(crate) const MSG_OSC2_PITCH_OFFER: &str = "Osc 2 / Pitch";
pub(crate) const MSG_OSC2_DETUNE_OFFER: &str = "Osc 2 / Detune";
pub(crate) const MSG_OSC2_FINE_OFFER: &str = "Osc 2 / Fine";
/// What moves a setting of the whole type.
pub(crate) const MSG_GRAIN_OFFER: &str = "Osc / Grain";
pub(crate) const MSG_SPREAD_OFFER: &str = "Osc / Spread";
pub(crate) const MSG_SUB_OFFER: &str = "Osc / Sub";
pub(crate) const MSG_DRIFT_OFFER: &str = "Osc / Drift";
/// The picture of a chip's sweep, and its axis of pitch.
pub(crate) const MSG_SWEEP_PICTURE: &str = "Sweep";
pub(crate) const MSG_PITCH_AXIS: &str = "Pitch";
