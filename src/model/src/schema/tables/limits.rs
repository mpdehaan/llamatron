// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


pub const MIN_PROBABILITY: i64 = 0;
pub const MAX_PROBABILITY: i64 = 100;
pub const MAX_NAME_LENGTH: i64 = 30;
pub(crate) const MAX_CLIP_NAME_LENGTH: i64 = 60;
pub const MIN_STEPS: i64 = 1;
pub const MIN_DEGREE: i64 = 1;
pub(crate) const MIN_SCENE_REPEAT: i64 = 1;
pub(crate) const MAX_SCENE_REPEAT: i64 = 999;
pub(crate) const MIN_RAMP_BARS: i64 = 1;
pub(crate) const MAX_RAMP_BARS: i64 = 9999;
pub const MAX_CLIP_REPEAT: i64 = 9999;
pub(crate) const MIN_DRAW_VALUE: i64 = -99;
pub(crate) const MAX_DRAW_VALUE: i64 = 99;
pub const MIN_DRAW_SLOTS: i64 = 1;
pub const MAX_DRAW_SLOTS: i64 = 64;
pub const MAX_STATEMENT_NUMBER: i64 = 9999;
pub const MIN_PROGRESSION_CHORDS: i64 = 1;
pub const MAX_PROGRESSION_CHORDS: i64 = 32;
pub const MIN_PROGRESSION_DEGREE: i64 = 1;
pub const MAX_PROGRESSION_DEGREE: i64 = 7;
pub const MAX_PROGRESSION_INVERSION: i64 = 2;
pub static INVERSIONS: &[i64] = &[1, 2, 3];
pub const MAX_STEP_ROW: i64 = 16;
pub const MIN_STEP_ROW: i64 = 1;
pub const MIN_GM_SOUND: i64 = 1;
pub const MAX_GM_SOUND: i64 = 128;
pub const GM_FAMILY_SIZE: i64 = 8;
pub(crate) const MIN_KEYSWITCH_LEAD: i64 = 0;
pub(crate) const MAX_KEYSWITCH_LEAD: i64 = 500;
pub(crate) const MIN_VELOCITY_PERCENT: i64 = 0;
pub(crate) const MAX_VELOCITY_PERCENT: i64 = 200;
pub const MIN_OCTAVE: i64 = 0;
pub const MAX_OCTAVE: i64 = 10;
pub const MIN_TEMPO: i64 = 20;
pub const MAX_TEMPO: i64 = 999;
pub const MIN_TEMPO_PERCENT: i64 = 10;
pub const MAX_TEMPO_PERCENT: i64 = 400;
pub const MIN_SCALE_LENGTH: i64 = 5;
pub const MAX_SCALE_LENGTH: i64 = 12;
pub const NEW_PATTERN_SCALE_LENGTH: i64 = 7;
pub const MAX_STEP_SIZE: i64 = 4;
pub const MAX_GATE: i64 = 4;
pub(crate) const MAX_TRANSPOSE: i64 = 24;
pub const MAX_STEPS: i64 = 4096;
pub const CC_LANES: usize = 4;
pub(crate) const MIN_GROOVE_AMOUNT: i64 = -50;
pub const MAX_GROOVE_AMOUNT: i64 = 50;
pub const MIN_GROOVE_CELLS: i64 = 1;
pub const MAX_GROOVE_CELLS: i64 = 32;
pub const MAX_GROOVE_CELL_LENGTH: i64 = 1;
pub(crate) const MIN_INSTRUMENT_LATENCY: i64 = 0;
pub(crate) const MAX_INSTRUMENT_LATENCY: i64 = 500;
pub(crate) const MIN_PAN: i64 = 0;
pub(crate) const MAX_PAN: i64 = 100;
/// The submixers an instrument may play into, counted from 1.
pub const FIRST_SUBMIXER: i64 = 1;
pub(crate) const SUBMIXERS: i64 = 4;
pub const MAX_PERCENT: i64 = 100;
pub const MATRIX_SLOTS: i64 = 6;

/// The most octaves an arpeggio climbs.
pub(crate) const MAX_OCTAVE_RANGE: i64 = 4;
/// The shortest a shape makes a note, as a percent of its length.
pub(crate) const MIN_ARTICULATE: i64 = 10;
/// The longest a shape makes a note, as a percent of its length.
pub(crate) const MAX_ARTICULATE: i64 = 200;
/// The most scale degrees a drift moves a note, either way.
pub(crate) const MAX_DRIFT_DEGREE: i64 = 7;
/// The most steps a drift takes from its A to its B.
pub(crate) const MAX_DRIFT_STEPS: i64 = 999;
/// The highest fret a capo or a hand position sits at.
pub(crate) const MAX_FRET: i64 = 12;
/// The most a strum fades across its strings, as a percent.
pub(crate) const MAX_STRUM_FADE: i64 = 50;
/// The most a strum's timing loosens, in milliseconds.
pub(crate) const MAX_LOOSE_TIMING: i64 = 50;
/// The longest a strum takes across its strings, in milliseconds.
pub(crate) const MAX_STRUM_SPREAD: i64 = 60;
/// The fewest strings a guitar chord is played on.
pub(crate) const MIN_GUITAR_STRINGS: i64 = 3;
/// The most strings a guitar chord is played on.
pub(crate) const MAX_GUITAR_STRINGS: i64 = 6;
/// The loosest a musician plays.
pub(crate) const MAX_LOOSENESS: i64 = 3;
/// The most a musician plays louder or softer.
pub const MAX_LOUDNESS: i64 = 3;
/// The most a swell adds on an accent.
pub(crate) const MAX_SWELL_ACCENT: i64 = 50;
/// The most a timing generator rushes or drags a step, as a percent.
pub(crate) const MAX_TIMING_AMOUNT: i64 = 50;
/// The least of a note's length a timing generator leaves, as a percent.
pub(crate) const MIN_SHORTEN: i64 = 10;
/// The most of a note's length a timing generator leaves, as a percent.
pub(crate) const MAX_SHORTEN: i64 = 95;
/// The most notes a ratchet plays in a step.
pub(crate) const MAX_RATCHET: i64 = 16;
/// The most semitones each note of a ratchet steps from the one before, either way.
pub(crate) const MAX_RATCHET_OFFSET: i64 = 24;
