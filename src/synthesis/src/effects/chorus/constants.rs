// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names of the chorus's own settings and of its circuits, as the set file and the spec write them.

/// The effect's name, as an effect block names it.
pub const NAME: &str = "chorus";

pub const CIRCUIT: &str = "chorus_circuit";
pub(crate) const SPEED: &str = "chorus_speed";
pub(crate) const DEPTH: &str = "chorus_depth";
/// The circuits.
pub const STRING_ENSEMBLE: &str = "string_ensemble";
