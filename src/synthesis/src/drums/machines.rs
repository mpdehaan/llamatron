// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! MechaDrum's machines, the drums that a voice chooses, and the models of each, which are the recipes it plays.

use std::sync::OnceLock;

use llamatron_core::editing::kinds::one_of::WordListKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

use crate::constants::spec;
use crate::registry::{self, RegisteredChoice};
use crate::synth::oscillators::drum_voice::{
    CLAP_MODEL, KICK_MODEL, RIM_MODEL, SNARE_MODEL, TOM_MODEL,
};
use crate::synth::oscillators::text;

/// A drum: its name, its models, its first the one it starts on, and the setting that chooses among them if it has
/// several. A model is registered by its word and name, standing for the recipe it plays.
pub struct Machine {
    pub name: &'static str,
    shown: &'static str,
    pub(crate) model: Option<&'static SettingDeclaration<WordListKind>>,
    models: &'static [RegisteredChoice<&'static str>],
}

/// A model of a word and name that plays a recipe.
const fn model(
    name: &'static str,
    shown: &'static str,
    recipe: &'static str,
) -> RegisteredChoice<&'static str> {
    RegisteredChoice { name, shown, value: recipe }
}

/// Every machine, in the order its picker offers them.
pub static MACHINES: &[Machine] = &[
    Machine {
        name: spec::CLAP,
        shown: text::MSG_MACHINE_CLAP,
        model: Some(&CLAP_MODEL),
        models: &[
            model(spec::LOOSE, text::MSG_MODEL_LOOSE, spec::CLAP),
            model(spec::EVEN, text::MSG_MODEL_EVEN, spec::EVEN_CLAP),
        ],
    },
    Machine {
        name: spec::COWBELL,
        shown: text::MSG_MACHINE_COWBELL,
        model: None,
        models: &[model(spec::COWBELL, text::MSG_MACHINE_COWBELL, spec::COWBELL)],
    },
    Machine {
        name: spec::HATS,
        shown: text::MSG_MACHINE_HATS,
        model: None,
        models: &[model(spec::HATS, text::MSG_MACHINE_HATS, spec::HATS)],
    },
    Machine {
        name: spec::KARPLUS,
        shown: text::MSG_MACHINE_KARPLUS,
        model: None,
        models: &[model(spec::KARPLUS, text::MSG_MACHINE_KARPLUS, spec::KARPLUS_DRUM)],
    },
    Machine {
        name: spec::KICK,
        shown: text::MSG_MACHINE_KICK,
        model: Some(&KICK_MODEL),
        models: &[
            model(spec::SINE, text::MSG_MODEL_SINE, spec::KICK),
            model(spec::HARD, text::MSG_MODEL_HARD, spec::HARD_KICK),
            model(spec::HELD, text::MSG_MODEL_HELD, spec::HELD_KICK),
            model(spec::MORPH, text::MSG_MODEL_MORPH, spec::SYNTH_KICK),
        ],
    },
    Machine {
        name: spec::RIM,
        shown: text::MSG_MACHINE_RIM,
        model: Some(&RIM_MODEL),
        models: &[
            model(spec::PLAIN, text::MSG_MODEL_PLAIN, spec::RIM),
            model(spec::CLIPPED, text::MSG_MODEL_CLIPPED, spec::CLIPPED_RIM),
        ],
    },
    Machine {
        name: spec::SNARE,
        shown: text::MSG_MACHINE_SNARE,
        model: Some(&SNARE_MODEL),
        models: &[
            model(spec::CLASSIC, text::MSG_MODEL_CLASSIC, spec::SNARE),
            model(spec::GATED, text::MSG_MODEL_GATED, spec::GATED_SNARE),
        ],
    },
    Machine {
        name: spec::TOM,
        shown: text::MSG_MACHINE_TOM,
        model: Some(&TOM_MODEL),
        models: &[
            model(spec::SKIN, text::MSG_MODEL_SKIN, spec::ACOUSTIC_TOM),
            model(spec::TRIANGLE, text::MSG_MODEL_TRIANGLE, spec::TRIANGLE_TOM),
        ],
    },
];

pub fn machine(name: &str) -> Option<&'static Machine> {
    MACHINES.iter().find(|machine| machine.name == name)
}

impl Machine {
    /// The recipe of a model, or of the first for a name that is none of the machine's.
    pub fn recipe(&self, model: &str) -> &'static str {
        let first = self.models.first().map_or("", |first| first.value);
        registry::named(self.models, model).unwrap_or(first)
    }
}

/// Every machine's word and name, as its Machine's picker offers them, worked out once.
pub(crate) fn machine_names() -> &'static [(&'static str, &'static str)] {
    static NAMES: OnceLock<Vec<(&'static str, &'static str)>> = OnceLock::new();
    NAMES.get_or_init(|| MACHINES.iter().map(|machine| (machine.name, machine.shown)).collect())
}

/// The words and names of a machine's models, as its Model's picker offers them, worked out once; none for a name
/// that is no machine.
pub(crate) fn model_names(name: &str) -> &'static [(&'static str, &'static str)] {
    type Names = Vec<(&'static str, Vec<(&'static str, &'static str)>)>;
    static NAMES: OnceLock<Names> = OnceLock::new();
    let names = NAMES.get_or_init(|| {
        MACHINES.iter().map(|machine| (machine.name, registry::offered(machine.models))).collect()
    });
    names.iter().find(|(machine, _)| *machine == name).map_or(&[], |(_, models)| models)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::drums::REGISTRY;

    #[test]
    fn the_models_of_the_machines_are_the_recipes_there_are() {
        let models = MACHINES.iter().flat_map(|machine| machine.models);
        let played: BTreeSet<&str> = models.map(|model| model.value).collect();
        let registered: BTreeSet<&str> = REGISTRY.iter().map(|entry| entry.name).collect();
        assert_eq!(played, registered);
    }
}
