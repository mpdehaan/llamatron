// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's playback: the open set turned into sound, read from the document and never changing it, in real time
//! through the transport, the player and the pattern preview, or offline through the renderer of the WAV export.

pub mod chords_under;
pub mod clock;
pub mod constants;
#[cfg(test)]
mod deleted_scenes_tests;
pub mod engine_setup;
pub mod error;
pub mod launches;
pub mod offline;
pub mod plugins;
pub mod realtime;
mod song_start;
pub mod sound_spec;
#[cfg(feature = "testing")]
pub mod testing;
pub mod unplayable_tracks;
