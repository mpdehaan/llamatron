// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A test synth and a test effect as VST3 plugins, and the making of their bundles in a test's folder, so that no test
//! of plugin hosting depends on what a computer has installed. One library is both: a bundle named for the effect is
//! the effect, any other the synth.

#[cfg(target_os = "macos")]
#[expect(clippy::expect_used, reason = "a failure here is the test's report")]
mod bundles;
#[cfg(target_os = "macos")]
mod constants;
#[cfg(target_os = "macos")]
#[expect(clippy::expect_used, reason = "a failure here is the test's report")]
mod loading_pause;
#[cfg(target_os = "macos")]
mod plugin;
#[cfg(target_os = "macos")]
mod received;

#[cfg(target_os = "macos")]
pub use bundles::{make_bundle, make_intel_bundle, test_folder, ModuleInfo, TestPluginKind};
#[cfg(target_os = "macos")]
pub use loading_pause::{pause_loading, resume_loading};
#[cfg(target_os = "macos")]
pub use received::{load_count, received_notes, ReceivedNote};

/// The test synth's delay before it was given a state, in samples.
pub const STARTING_DELAY: u32 = 0;
/// The controller the test synth maps to its level: MIDI's channel volume.
pub const LEVEL_CONTROLLER: u8 = 7;
/// The test synth's level before it was given a state, the peak of its sine.
pub const STARTING_LEVEL: f32 = 0.5;
/// A level below silence, which ends the plugin's process at the next span it plays, as a plugin that crashes does.
pub const CRASHING_LEVEL: f32 = -1.0;
/// The level a test plugin's window sets as it is asked for, as a person turning its knob there would.
pub const WINDOW_LEVEL: f32 = 0.25;

/// The test synth's saved state: its delay in samples and its level, as its component's block of bytes.
pub fn synth_state(delay: u32, level: f32) -> Vec<u8> {
    delay.to_le_bytes().into_iter().chain(level.to_le_bytes()).collect()
}
