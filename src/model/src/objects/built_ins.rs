// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The generators built into a track or a clip, kept by kind: one kind's settings read out, and stored back at the
//! kind's place, a kind left with no settings taken out and the whole list taken out once no kind is left.

use llamatron_core::data::Data;
use llamatron_strings::utils::pairs::put;

use crate::objects::generators::GeneratorSettings;
use crate::schema::tables::generator_registry::GENERATOR_REGISTRY;

/// One kind's settings in a holder's built-in generators; None where the holder builds in no such kind.
pub(crate) fn built_in_of(built_ins: Option<&Data>, kind: &str) -> Option<GeneratorSettings> {
    let entry = GENERATOR_REGISTRY.iter().find(|entry| entry.name == kind)?;
    let settings = built_ins?.get(kind)?;
    Some(GeneratorSettings::of_checked(entry.name, settings))
}

/// A holder's built-in generators with one kind's settings stored, or taken out with None; None once no kind is left.
pub(crate) fn with_built_in(
    built_ins: Option<&Data>,
    kind: &str,
    settings: Option<&GeneratorSettings>,
) -> Option<Data> {
    let mut kinds: Vec<(Data, Data)> =
        built_ins.and_then(Data::as_map).map(<[(Data, Data)]>::to_vec).unwrap_or_default();
    let key = Data::text(kind);
    match settings {
        Some(settings) => put(&mut kinds, key, settings.to_data()),
        None => kinds.retain(|(found, _)| *found != key),
    }
    kinds.retain(|(_, settings)| has_settings(settings));
    (!kinds.is_empty()).then_some(Data::Map(kinds))
}

/// Whether one kind's settings hold any setting at all.
fn has_settings(settings: &Data) -> bool {
    settings.as_map().is_some_and(|pairs| !pairs.is_empty())
}
