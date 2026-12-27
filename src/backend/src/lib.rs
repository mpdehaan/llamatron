// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's backend: the built-in synths, FluidSynth, the plugins' processes, the MIDI sender, the MIDI input
//! reader and the sound card, which llamatron runs on threads of its own.

pub mod audio;
pub mod built_in_event;
pub mod constants;
pub mod daemon;
pub mod engine;
pub mod export_progress;
pub mod fluid;
pub mod input;
pub mod instant_place;
pub mod instrument;
pub mod key_message;
#[cfg(all(test, target_os = "macos"))]
mod loaded_test_plugin;
pub mod midi_input;
pub mod mixers;
pub mod plugin_process;
pub mod protocol;
pub mod sender;
#[cfg(test)]
mod waiting;

/// In the tests, an allocator that counts every allocation made inside `assert_no_alloc`, so that a test can hold the
/// audio callback's work to allocating nothing.
#[cfg(test)]
#[global_allocator]
static ALLOCATOR: assert_no_alloc::AllocDisabler = assert_no_alloc::AllocDisabler;
