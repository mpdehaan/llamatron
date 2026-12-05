// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names of the Pitch Shifter's own settings and their choices, as the set file and the spec write them.

/// The effect's name, as an effect block names it.
pub const NAME: &str = "pitch_shifter";

pub const MODE: &str = "shift_mode";
pub const PITCH_STEPS: &str = "shift_pitch_steps";
pub const PITCH_SEMITONES: &str = "shift_pitch_semitones";
pub const STEPS: &str = "shift_steps";
pub const SWARM: &str = "swarm";
pub const CHORD: &str = "shift_chord";
pub const GRAIN_RATE: &str = "grain_rate";
pub const GRIT: &str = "grit";
pub const CLIMB: &str = "climb";
pub const SIZE: &str = "throat_size";
pub const VOWEL: &str = "vowel";
pub const CARRIER: &str = "carrier";
pub const HOLD: &str = "carrier_hold";

/// The modes.
pub const GRANULATE: &str = "granulate";
pub const VOCALIZE: &str = "vocalize";
pub const DIGITIZE: &str = "digitize";

/// What Pitch counts in.
pub const SCALE_STEPS: &str = "scale_steps";
pub const SEMITONES: &str = "semitones";

/// The chords stacked above the shifted note, after none.
pub const THIRD: &str = "third";
pub const FIFTH: &str = "fifth";
pub const THIRD_AND_FIFTH: &str = "third_and_fifth";
pub const SEVENTH_CHORD: &str = "seventh_chord";

/// The grain rates set as shares of the playing note.
pub const HALF_NOTE: &str = "half_note";
pub const WHOLE_NOTE: &str = "note";
pub const DOUBLE_NOTE: &str = "double_note";
