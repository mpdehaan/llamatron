// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the scene, clip and track pages share of the generators they hold: the generators they list, and those built in.

use llamatron_core::data::Data;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::GeneratorSettings;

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
