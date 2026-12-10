// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A drum instrument: its machine and knobs, its choke group, and the pitch its recipes are played at.

use llamatron_core::data::Data;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::drums::machines::machine;
use llamatron_synthesis::values::{as_number, field, is_on, numbers, word};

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

/// The recipe of the machine and the model a spec names, or none for a machine there is not.
fn recipe(spec: &Data) -> &'static str {
    let Some(machine) = machine(word(spec, spec::MACHINE, spec::KICK)) else {
        return "";
    };
    let model = machine.model_key.map_or("", |key| word(spec, key, ""));
    machine.recipe(model)
}

impl Drum {
    /// The drum a spec describes, playing at its own pitch on a note.
    pub(super) fn compiled(spec: &Data, tuned_from: f64) -> Drum {
        // A Choke of 0 chokes nothing; any other group is choked by the drums of its own number.
        let choke = field(spec, spec::CHOKE)
            .and_then(as_number)
            .map(|group| group as i64)
            .filter(|group| *group != 0);
        Drum {
            recipe: recipe(spec),
            knobs: numbers(spec, spec::KNOBS),
            choke,
            overlap: is_on(spec, spec::OVERLAP),
            tuned_from,
        }
    }

    /// The note a recipe renders for a note played.
    pub fn recipe_pitch(&self, pitch: f64) -> f64 {
        pitch - self.tuned_from + RECIPES_TUNED_AT
    }
}
