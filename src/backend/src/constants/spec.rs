// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names of a sound as the tracker writes it and the backend reads it: its parts, settings and their values.

/// The submixer an instrument plays into, counted from 1.
pub const MIXER: &str = "mixer";

/// Where an instrument stands between the speakers, 0 left, 50 the middle, 100 right.
pub const PAN: &str = "pan";
pub const TUNED_FROM: &str = "tuned_from";
