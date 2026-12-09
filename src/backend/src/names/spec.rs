// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names of a sound as the tracker writes it and the backend reads it: its parts, settings and their values.

pub const ENVELOPES: &str = "envelopes";
pub const FILTER: &str = "filter";
pub const FILTER_PER_NOTE: &str = "filter_per_note";
pub const GLIDE_SHAPE: &str = "glide_shape";
pub const LFOS: &str = "lfos";

/// The main mixer in the mixers' spec, which the submixers feed.
pub const MASTER: &str = "master";

/// The submixer an instrument plays into, counted from 1, and the submixers in the mixers' spec.
pub const MIXER: &str = "mixer";
pub const MIXERS: &str = "mixers";
pub const NO_DEVICE: &str = "no_device";

/// Where an instrument stands between the speakers, 0 left, 0.5 the middle, 1 right.
pub const PAN: &str = "pan";
pub const SETTINGS: &str = "settings";
pub const STREAM: &str = "stream";
pub const TOO_SLOW: &str = "too_slow";
pub const TUNED_FROM: &str = "tuned_from";
pub const VOLUME: &str = "volume";

/// The submixer each FluidSynth channel plays into, counted from 1, a list by channel.
pub const FLUID_EFFECTS: &str = "fluid_effects";
pub const FLUID_SUBMIXERS: &str = "fluid_submixers";
