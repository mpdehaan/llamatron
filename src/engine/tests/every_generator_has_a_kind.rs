// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of generator a clip's chain can hold are the generators a set can hold: each generator the model
//! registers is a kind, by the word a set writes it as, and each kind is a generator the model registers.

use llamatron_model::schema::tables::file_format::GeneratorKind;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;

#[test]
fn every_registered_generator_is_a_kind_and_every_kind_is_registered() {
    for entry in GENERATOR_REGISTRY {
        let kind = GeneratorKind::named(entry.name);
        assert!(kind.is_some(), "no kind for the generator {}", entry.name);
    }
    for kind in GeneratorKind::ALL {
        let registered = GENERATOR_REGISTRY
            .iter()
            .any(|entry| entry.name == kind.word());
        assert!(registered, "no generator for the kind {}", kind.word());
    }
}
