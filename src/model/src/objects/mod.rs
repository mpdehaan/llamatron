// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The objects a set file stores.

pub(crate) mod built_ins;
pub mod choices;
pub mod clip;
#[cfg(test)]
mod described_walk;
pub mod fluidsynth_tracks;
pub(crate) mod fracturing;
pub mod generators;
pub mod gm_sounds;
pub mod groove_choice;
pub mod instrument;
pub mod instrument_owner;
pub mod instrument_previews;
pub mod instrument_settings;
pub mod kit_hits;
pub mod named;
pub mod named_keyswitch;
pub(crate) mod named_keyswitch_settings;
pub(crate) mod named_list;
pub(crate) mod named_settings;
pub mod naming;
pub mod pattern;
pub(crate) mod pattern_settings;
pub(crate) mod rename;
pub(crate) mod row_choices;
pub(crate) mod scale_pickers;
pub mod scene;
pub mod setlist;
pub mod song;
pub(crate) mod step_checks;
pub mod track;
pub mod track_type;
