// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A drum instrument: its machine and knobs, its choke group, and the pitch its recipes are played at.

const RECIPES_TUNED_AT: f64 = 60.0;

#[derive(Clone)]
/// A drum: its choke group and whether its hits overlap, and the note its recipes play at their own pitch on.
pub struct Drum {
    pub machine: String,
    pub knobs: Vec<f64>,
    pub choke: Option<i64>,
    pub overlap: bool,
    pub(super) tuned_from: f64,
}

impl Drum {
    /// The note a recipe renders for a note played.
    pub fn recipe_pitch(&self, pitch: f64) -> f64 {
        pitch - self.tuned_from + RECIPES_TUNED_AT
    }
}
