// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The messages the tracker and the backend's two serving loops hand each other across channels, all within
//! llamatron's one process: what the tracker asks of the live loop (live.rs) and of the offline renderer (offline.rs),
//! what the backend answers (answers.rs), and how a sound's or the mixers' settings, which cross as the set's data,
//! become the values the backend compiles them from (spec_value.rs).

pub mod answers;
pub mod live;
pub mod offline;
pub mod spec_value;

/// FluidSynth as the backend loads it: its library, its SoundFont and how loud it plays.
#[derive(Clone, Debug, PartialEq)]
pub struct FluidSettings {
    pub library: String,
    pub soundfont: String,
    pub gain: f64,
}
