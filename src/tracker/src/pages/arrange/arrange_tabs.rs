// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the scene, clip and track pages share of the generators they hold: the generators they list, each by its kind,
//! and those built in, by the kind of track.

use llamatron_core::data::Data;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;

use crate::pages::generators::generators_page::label_of;
use crate::prelude::*;

pub(crate) fn listed_generator(setlist: &Setlist, name: &str) -> String {
    let kind = GENERATOR_REGISTRY
        .iter()
        .find(|entry| setlist.item(entry.section, name).is_some())
        .map_or(labels::MSG_CHAIN_LABEL, |entry| label_of(entry.name));
    named(labels::MSG_LISTED_GENERATOR, &[(fill::KIND, kind.into()), (fill::NAME, name.into())])
}

pub(crate) fn chain_names(chains: Option<&Data>) -> Vec<String> {
    chains.and_then(Data::as_list).map_or(Vec::new(), |names| {
        names.iter().filter_map(|name| name.as_str().map(str::to_string)).collect()
    })
}

/// Whether a holder's built-in generator is there and switched on.
pub(crate) fn is_built_in_on(settings: Option<GeneratorSettings>) -> bool {
    settings.is_some_and(|settings| settings.is_switched_on())
}

pub(crate) fn tab_label_of(kind: &str) -> String {
    use llamatron_model::objects::generators::{
        accompaniment, arp, chords, musician, phrasing, timing,
    };
    match kind {
        generators::CHORDS => chords::MSG_TAB_LABEL,
        generators::ARP => arp::MSG_TAB_LABEL,
        generators::ACCOMPANIMENT => accompaniment::MSG_TAB_LABEL,
        generators::MUSICIAN => musician::MSG_TAB_LABEL,
        generators::TIMING => timing::MSG_TAB_LABEL,
        _ => phrasing::MSG_TAB_LABEL,
    }
    .to_string()
}

/// The generators built into a track of a kind and its clips, in the order of their tabs.
pub(crate) fn built_in_kinds(track: TrackType) -> Vec<&'static str> {
    let mut kinds: Vec<(i64, &'static str)> = GENERATOR_REGISTRY
        .iter()
        .filter(|entry| suits(entry.name, track))
        .filter_map(|entry| entry.built_in_place.map(|place| (place, entry.name)))
        .collect();
    kinds.sort();
    kinds.into_iter().map(|(_, name)| name).collect()
}

/// Whether a kind of generator is offered on a kind of track: a drum track, a kit or a single drum, has no chords,
/// strumming or melodic phrasing for Chords, Accompaniment and Phrasing to work on, and a kit no pitches for an arp.
pub(crate) fn suits(generator: &str, track: TrackType) -> bool {
    let melodic = [generators::CHORDS, generators::ACCOMPANIMENT, generators::PHRASING];
    let pitched = [generators::ARP];
    match track {
        TrackType::Normal => true,
        TrackType::Drum => !melodic.contains(&generator),
        TrackType::Kit => !melodic.contains(&generator) && !pitched.contains(&generator),
    }
}
