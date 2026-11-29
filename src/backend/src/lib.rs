// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's backend: the built-in synths, FluidSynth, the MIDI sender and the sound card, which llamatron runs on
//! threads of its own.

pub mod audio;
pub mod daemon;
pub mod drums;
pub mod dsp;
pub mod effects;
pub mod engine;
pub mod envelopes;
pub mod filters;
pub mod fluid;
pub mod instrument;
pub mod modulation;
pub mod oscillators;
pub mod protocol;
pub mod registry;
pub mod sender;

/// In the tests, an allocator that counts every allocation made inside `assert_no_alloc`, so that a test can hold the
/// audio callback's work to allocating nothing.
#[cfg(test)]
#[global_allocator]
static ALLOCATOR: assert_no_alloc::AllocDisabler = assert_no_alloc::AllocDisabler;
