// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names playback gives the MIDI ports it plays through.

/// The names of the MIDI ports llamatron opens: FluidSynth's, and the built-in synths', each followed by its number.
pub(crate) const FLUIDSYNTH_PORT_PREFIX: &str = "llamatron FluidSynth";
pub(crate) const BUILT_IN_PORT_PREFIX: &str = "llamatron built-in";
/// The name of the port of a plugin's slot, followed by the slot's number.
pub(crate) const PLUGIN_PORT_PREFIX: &str = "llamatron plugin";
/// The name of the port of an audio input's slot, followed by the slot's number.
pub(crate) const INPUT_PORT_PREFIX: &str = "llamatron audio input";
