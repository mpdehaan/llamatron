// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The generator kinds the model knows: each one's name, its section of a set, and where its built-in one runs.
use llamatron_core::editing::described::ObjectLayout;
use llamatron_strings::{fill, labels, messages, named};

use crate::objects::generators::constants::generators;
use crate::objects::generators::{
    accompaniment, arp, chords, drift, hocket, musician, phrasing, shapes, timing,
    GeneratorSettings, GeneratorSettingsContext,
};
use crate::objects::setlist::Setlist;

/// A generator kind as the model knows it: its name, its section of a set, where its built-in one runs, or None, and its
/// layout.
#[derive(Clone, Copy, Debug)]
pub struct GeneratorEntry {
    pub name: &'static str,
    pub section: &'static str,
    pub built_in_place: Option<i64>,
    /// The name a page shows the kind by, such as Chords.
    pub label: &'static str,
    /// The word an undo's message names one of the kind by.
    pub changed_word: &'static str,
    /// Its settings in its file's order and where its page places them.
    pub(crate) layout: fn() -> ObjectLayout<GeneratorSettings, GeneratorSettingsContext>,
}

pub static GENERATOR_REGISTRY: &[GeneratorEntry] = &[
    GeneratorEntry {
        name: generators::ARP,
        section: generators::ARPS,
        built_in_place: Some(20),
        label: arp::MSG_LABEL,
        changed_word: arp::MSG_CHANGED_WORD,
        layout: arp::layout,
    },
    GeneratorEntry {
        name: generators::CHORDS,
        section: generators::CHORDS,
        built_in_place: Some(10),
        label: chords::MSG_LABEL,
        changed_word: chords::MSG_CHANGED_WORD,
        layout: chords::layout,
    },
    GeneratorEntry {
        name: generators::DRIFT,
        section: generators::DRIFTS,
        built_in_place: None,
        label: drift::MSG_LABEL,
        changed_word: drift::MSG_CHANGED_WORD,
        layout: drift::layout,
    },
    GeneratorEntry {
        name: generators::ACCOMPANIMENT,
        section: generators::ACCOMPANIMENTS,
        built_in_place: Some(30),
        label: accompaniment::MSG_LABEL,
        changed_word: accompaniment::MSG_CHANGED_WORD,
        layout: accompaniment::layout,
    },
    GeneratorEntry {
        name: generators::HOCKET,
        section: generators::HOCKETS,
        built_in_place: None,
        label: hocket::MSG_LABEL,
        changed_word: hocket::MSG_CHANGED_WORD,
        layout: hocket::layout,
    },
    GeneratorEntry {
        name: generators::MUSICIAN,
        section: generators::MUSICIANS,
        built_in_place: Some(40),
        label: musician::MSG_LABEL,
        changed_word: musician::MSG_CHANGED_WORD,
        layout: musician::layout,
    },
    GeneratorEntry {
        name: generators::PHRASING,
        section: generators::PHRASINGS,
        built_in_place: Some(70),
        label: phrasing::MSG_LABEL,
        changed_word: phrasing::MSG_CHANGED_WORD,
        layout: phrasing::layout,
    },
    GeneratorEntry {
        name: generators::SHAPES,
        section: generators::SHAPES,
        built_in_place: None,
        label: shapes::MSG_LABEL,
        changed_word: shapes::MSG_CHANGED_WORD,
        layout: shapes::layout,
    },
    GeneratorEntry {
        name: generators::TIMING,
        section: generators::TIMINGS,
        built_in_place: Some(60),
        label: timing::MSG_LABEL,
        changed_word: timing::MSG_CHANGED_WORD,
        layout: timing::layout,
    },
];

/// The label of the kind of generator a section of the set holds; a chain's where no kind holds it.
pub fn section_label(section: &str) -> &'static str {
    let entry = GENERATOR_REGISTRY.iter().find(|entry| entry.section == section);
    entry.map_or(labels::MSG_CHAIN_LABEL, |entry| entry.label)
}

/// A generator a set holds, by its kind's label and its name, such as "Chords (verse)"; a chain where no kind holds it.
pub fn listed_generator(setlist: &Setlist, name: &str) -> String {
    let entry = GENERATOR_REGISTRY.iter().find(|entry| setlist.item(entry.section, name).is_some());
    let kind = section_label(entry.map_or("", |entry| entry.section));
    named(labels::MSG_LISTED_GENERATOR, &[(fill::KIND, kind.into()), (fill::NAME, name.into())])
}

/// The generators a scene, a track or a clip lists, each by its kind and name, else none.
pub fn listed_chains(setlist: &Setlist, names: &[String]) -> String {
    let listed: Vec<String> = names.iter().map(|name| listed_generator(setlist, name)).collect();
    if listed.is_empty() {
        return llamatron_strings::marks::MSG_NONE_SHOWN.to_string();
    }
    listed.join(messages::MSG_LIST_JOIN)
}
