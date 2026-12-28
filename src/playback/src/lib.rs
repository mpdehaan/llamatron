// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's playback: the open set turned into sound, read from the document and never changing it, in real time
//! through the transport, the player and the pattern preview, or offline through the renderer of the WAV export.

mod app_files;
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
mod shared_instrument;
pub mod song_recording;
mod song_start;
pub mod sound_spec;
#[cfg(feature = "testing")]
pub mod testing;
pub mod unplayable_tracks;

/// What an instrument's output is measured to play, for the crates above, which do not use the backend.
pub use llamatron_backend::engine::metering::OutputReading;
/// How far an export's sound has got, and its cancel, for the crates above, which do not use the backend.
pub use llamatron_backend::export_progress;
/// The sound inputs and the hardware synths that a test connects, for the crates above, which do not use the backend.
#[cfg(feature = "testing")]
pub use llamatron_backend::input::testing as stand_in;
