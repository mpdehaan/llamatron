// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The objects a set file stores.

pub mod built_ins;
pub mod choices;
pub mod clip;
#[cfg(test)]
mod described_walk;
pub mod fluidsynth_tracks;
pub mod fracturing;
pub mod generators;
pub mod groove_choice;
pub mod holder;
pub mod instrument;
pub mod instrument_owner;
pub mod instrument_previews;
pub mod instrument_settings;
pub mod kit_hits;
pub mod named;
pub mod named_choice;
pub mod named_keyswitch;
pub mod named_keyswitch_settings;
pub mod named_list;
pub mod named_settings;
pub mod naming;
pub mod pattern;
pub mod pattern_settings;
pub mod rename;
pub(crate) mod row_choices;
pub mod scene;
pub mod setlist;
pub mod song;
pub mod step_checks;
pub mod track;
pub mod track_kind;
