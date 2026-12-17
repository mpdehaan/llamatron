// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The closed sets of values that a set's, a song's and a clip's settings are chosen from, each value knowing its word
//! in the file and the name a page shows it by.

pub mod accidental_sign;
pub mod chord_quality;
pub mod constants;
pub mod drifted_value;
pub mod fade_apply;
pub mod follow_action;
pub mod guitar;
pub mod guitar_stroke;
pub(crate) mod live_responsiveness;
pub mod morph_style;
pub mod musician;
pub mod note_doubling;
pub(crate) mod octave_labels;
pub mod pattern_order;
pub mod ramp;
pub(crate) mod restart;
pub mod root_name;
pub mod scene_section;
pub mod set_section;
pub mod shape;
pub mod sound_engine;
pub mod step_direction;
pub mod step_dot;
pub mod time_lengths;
pub mod written_chord;
