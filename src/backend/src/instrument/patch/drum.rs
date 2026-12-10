// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A drum instrument: its machine and knobs, its choke group, and the pitch its recipes are played at.

use llamatron_synthesis::drums::machines::machine;
use llamatron_synthesis::synth::oscillators::drum_voice::DrumVoiceSettings;

const RECIPES_TUNED_AT: f64 = 60.0;

#[derive(Clone)]
/// A drum: its recipe and knobs, its choke group and whether its hits overlap, and the note its recipe plays at its own
/// pitch on.
pub struct Drum {
    pub recipe: &'static str,
    pub knobs: Vec<f64>,
    pub choke: Option<i64>,
    pub overlap: bool,
    tuned_from: f64,
}

/// The recipe of a voice's machine and its model, or none for a machine there is not.
fn recipe(voice: &DrumVoiceSettings) -> &'static str {
    machine(voice.machine()).map_or("", |machine| machine.recipe(voice.model()))
}

impl Drum {
    /// The drum a voice describes, playing at its own pitch on a note.
    pub(super) fn compiled(voice: &DrumVoiceSettings, tuned_from: f64) -> Drum {
        // A Choke of 0 chokes nothing; any other group is choked by the drums of its own number.
        let choke = Some(voice.choke()).filter(|group| *group != 0);
        Drum {
            recipe: recipe(voice),
            // The knobs as written: a hit falls back to the middle of a knob left out, and seeds its noise from these.
            knobs: voice.knobs().as_written().into_iter().map(|knob| knob as f64).collect(),
            choke,
            overlap: voice.overlap(),
            tuned_from,
        }
    }

    /// The note a recipe renders for a note played.
    pub fn recipe_pitch(&self, pitch: f64) -> f64 {
        pitch - self.tuned_from + RECIPES_TUNED_AT
    }
}
