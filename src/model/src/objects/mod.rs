// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The objects a set file stores, and those that the program's own files store.

pub(crate) mod built_ins;
pub mod choices;
pub mod clip;
pub mod computer_devices;
#[cfg(test)]
mod described_walk;
pub mod fluidsynth_tracks;
pub mod fracturing;
pub mod generators;
pub mod global;
pub mod groove;
pub mod ids;
pub mod instrument;
pub mod midi_devices;
pub(crate) mod named_list;
pub mod naming;
pub mod pattern;
pub mod plugin_effects;
pub mod plugin_places;
pub(crate) mod rename;
pub(crate) mod row_choices;
pub mod scale;
pub mod scene;
pub mod setlist;
pub mod song;
pub(crate) mod step_count;
pub mod track;
pub mod track_type;
