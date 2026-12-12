// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The environment variables llamatron reads: the system's own, and the ones its development tools are told by.

/// The person's home folder, and the folders the system looks for programs in.
pub(crate) const HOME: &str = "HOME";
pub(crate) const PATH: &str = "PATH";
/// The seed the WAV export example plays with.
pub const LLAMATRON_SEED: &str = "LLAMATRON_SEED";
/// The FluidSynth library and the SoundFont to use in place of the ones llamatron looks for.
pub(crate) const LLAMATRON_FLUIDSYNTH_LIBRARY: &str = "LLAMATRON_FLUIDSYNTH_LIBRARY";
pub(crate) const LLAMATRON_SOUNDFONT: &str = "LLAMATRON_SOUNDFONT";
