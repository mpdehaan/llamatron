// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! MechaDrum's machines, the drums that a voice chooses, and the models of each, which are the recipes it plays.

use llamatron_names::spec;

/// One version of a drum, and the recipe that renders it.
pub struct Model {
    pub name: &'static str,
    pub recipe: &'static str,
}

/// A drum: its models, its first the one it starts on, and the setting that chooses among them if it has several.
pub struct Machine {
    pub name: &'static str,
    pub model_key: Option<&'static str>,
    pub models: &'static [Model],
}

/// A model of a name that plays a recipe.
const fn model(name: &'static str, recipe: &'static str) -> Model {
    Model { name, recipe }
}

/// Every machine, in the order its picker offers them.
pub static MACHINES: &[Machine] = &[
    Machine {
        name: spec::KICK,
        model_key: Some(spec::KICK_MODEL),
        models: &[
            model(spec::SINE, spec::KICK),
            model(spec::HARD, spec::HARD_KICK),
            model(spec::HELD, spec::HELD_KICK),
            model(spec::MORPH, spec::SYNTH_KICK),
        ],
    },
    Machine {
        name: spec::SNARE,
        model_key: Some(spec::SNARE_MODEL),
        models: &[
            model(spec::CLASSIC, spec::SNARE),
            model(spec::GATED, spec::GATED_SNARE),
        ],
    },
    Machine {
        name: spec::CLAP,
        model_key: Some(spec::CLAP_MODEL),
        models: &[
            model(spec::LOOSE, spec::CLAP),
            model(spec::EVEN, spec::EVEN_CLAP),
        ],
    },
    Machine {
        name: spec::RIM,
        model_key: Some(spec::RIM_MODEL),
        models: &[
            model(spec::PLAIN, spec::RIM),
            model(spec::CLIPPED, spec::CLIPPED_RIM),
        ],
    },
    Machine {
        name: spec::TOM,
        model_key: Some(spec::TOM_MODEL),
        models: &[
            model(spec::SKIN, spec::ACOUSTIC_TOM),
            model(spec::TRIANGLE, spec::TRIANGLE_TOM),
        ],
    },
    Machine {
        name: spec::HATS,
        model_key: None,
        models: &[model(spec::HATS, spec::HATS)],
    },
    Machine {
        name: spec::COWBELL,
        model_key: None,
        models: &[model(spec::COWBELL, spec::COWBELL)],
    },
    Machine {
        name: spec::KARPLUS,
        model_key: None,
        models: &[model(spec::KARPLUS, spec::KARPLUS_DRUM)],
    },
];

pub fn machine(name: &str) -> Option<&'static Machine> {
    MACHINES.iter().find(|machine| machine.name == name)
}

impl Machine {
    /// The recipe of a model, or of the first for a name that is none of the machine's.
    pub fn recipe(&self, model: &str) -> &'static str {
        let chosen = self.models.iter().find(|found| found.name == model);
        let chosen = chosen.or(self.models.first());
        chosen.map_or("", |model| model.recipe)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::drums::REGISTRY;

    #[test]
    fn the_models_of_the_machines_are_the_recipes_there_are() {
        let models = MACHINES.iter().flat_map(|machine| machine.models);
        let played: BTreeSet<&str> = models.map(|model| model.recipe).collect();
        let registered: BTreeSet<&str> = REGISTRY.iter().map(|entry| entry.name).collect();
        assert_eq!(played, registered);
    }
}
