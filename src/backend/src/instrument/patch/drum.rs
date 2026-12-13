// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A drum instrument: its machine and knobs, its choke group, and the pitch its recipes are played at.

use llamatron_core::editing::described::HasSettings;
use llamatron_synthesis::drums::machines::machine;
use llamatron_synthesis::synth::oscillators::drum_voice::{model_of, CHOKE, MACHINE, OVERLAP};

const RECIPES_TUNED_AT: f64 = 60.0;

#[derive(Clone)]
/// A drum: its recipe and knobs, its choke group and whether its hits overlap, and the note its recipe plays at its own
/// pitch on.
pub(crate) struct Drum {
    pub(crate) recipe: &'static str,
    pub(crate) knobs: Vec<f64>,
    pub(crate) choke: Option<i64>,
    pub(crate) overlap: bool,
    tuned_from: f64,
}

/// The recipe of a voice's machine and its model, or none for a machine there is not.
fn recipe(voice: &impl HasSettings) -> &'static str {
    machine(voice.get(&MACHINE)).map_or("", |machine| machine.recipe(model_of(voice)))
}

impl Drum {
    /// The drum a voice describes, with the knobs its hits play, playing at its own pitch on a note.
    pub(super) fn compiled(voice: &impl HasSettings, knobs: Vec<i64>, tuned_from: f64) -> Drum {
        // A Choke of 0 chokes nothing; any other group is choked by the drums of its own number.
        let choke = Some(voice.get(&CHOKE)).filter(|group| *group != 0);
        Drum {
            recipe: recipe(voice),
            // A hit falls back to the middle of a knob left out, and seeds its noise from these.
            knobs: knobs.into_iter().map(|knob| knob as f64).collect(),
            choke,
            overlap: voice.get(&OVERLAP),
            tuned_from,
        }
    }

    /// The note a recipe renders for a note played.
    pub(crate) fn recipe_pitch(&self, pitch: f64) -> f64 {
        pitch - self.tuned_from + RECIPES_TUNED_AT
    }
}
