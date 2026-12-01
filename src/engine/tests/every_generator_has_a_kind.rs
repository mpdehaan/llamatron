// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of generator a clip's chain can hold are the generators a set can hold: each generator the model
//! registers is a kind, by the word a set writes it as, and each kind is a generator the model registers.

use llamatron_model::schema::tables::file_format::GeneratorKind;
use llamatron_model::schema::tables::plugins::PLUGINS;

#[test]
fn every_registered_generator_is_a_kind_and_every_kind_is_registered() {
    for plugin in PLUGINS {
        let kind = GeneratorKind::named(plugin.name);
        assert!(kind.is_some(), "no kind for the generator {}", plugin.name);
    }
    for kind in GeneratorKind::ALL {
        let registered = PLUGINS.iter().any(|plugin| plugin.name == kind.word());
        assert!(registered, "no generator for the kind {}", kind.word());
    }
}
