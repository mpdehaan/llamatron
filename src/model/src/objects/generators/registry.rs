// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The generator kinds the model knows: each one's name, its section of a set, and where its built-in one runs.
use llamatron_core::editing::described::ObjectLayout;
use llamatron_strings::{fill, labels, messages, named};

use crate::objects::generators::constants::generators;
use crate::objects::generators::hand_playing::HandPlaying;
use crate::objects::generators::{
    accompaniment, arp, chords, phrasing, timing, GeneratorSettings, GeneratorSettingsContext,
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
    /// Its settings in its file's order and where its page places them.
    pub(crate) layout: fn() -> ObjectLayout<GeneratorSettings, GeneratorSettingsContext>,
    /// How it plays through an instrument that a hand frets; None for a kind that plays there as through any other.
    pub(crate) hand_playing: Option<HandPlaying>,
}

pub static GENERATOR_REGISTRY: &[GeneratorEntry] = &[
    GeneratorEntry {
        name: generators::ARP,
        section: generators::ARPS,
        built_in_place: Some(20),
        label: arp::MSG_LABEL,
        layout: arp::layout,
        hand_playing: None,
    },
    GeneratorEntry {
        name: generators::CHORDS,
        section: generators::CHORDS,
        built_in_place: Some(10),
        label: chords::MSG_LABEL,
        layout: chords::layout,
        hand_playing: None,
    },
    GeneratorEntry {
        name: generators::ACCOMPANIMENT,
        section: generators::ACCOMPANIMENTS,
        built_in_place: Some(30),
        label: accompaniment::MSG_LABEL,
        layout: accompaniment::layout,
        hand_playing: Some(accompaniment::HAND_PLAYING),
    },
    GeneratorEntry {
        name: generators::PHRASING,
        section: generators::PHRASINGS,
        built_in_place: Some(70),
        label: phrasing::MSG_LABEL,
        layout: phrasing::layout,
        hand_playing: None,
    },
    GeneratorEntry {
        name: generators::TIMING,
        section: generators::TIMINGS,
        built_in_place: Some(60),
        label: timing::MSG_LABEL,
        layout: timing::layout,
        hand_playing: None,
    },
];

impl GeneratorEntry {
    /// The entry of a kind of generator, by its name; None for no kind.
    pub fn of_kind(kind: &str) -> Option<&'static GeneratorEntry> {
        GENERATOR_REGISTRY.iter().find(|entry| entry.name == kind)
    }

    /// The entry of the kind of generator a section of the set holds; None for a section of another kind of item.
    pub fn of_section(section: &str) -> Option<&'static GeneratorEntry> {
        GENERATOR_REGISTRY.iter().find(|entry| entry.section == section)
    }
}

/// The label of the kind of generator a section of the set holds; none for another section.
pub fn section_label(section: &str) -> &'static str {
    GeneratorEntry::of_section(section).map_or("", |entry| entry.label)
}

/// Every generator kind, by their labels in the order of the alphabet, as a list of kinds to add offers them.
pub fn kinds_by_label() -> Vec<&'static GeneratorEntry> {
    let mut kinds: Vec<&GeneratorEntry> = GENERATOR_REGISTRY.iter().collect();
    kinds.sort_by_key(|kind| kind.label.to_lowercase());
    kinds
}

/// The kind of the generator a set holds by a name.
pub fn kind_of(setlist: &Setlist, name: &str) -> Option<&'static GeneratorEntry> {
    GENERATOR_REGISTRY.iter().find(|entry| setlist.item(entry.section, name).is_some())
}

/// A generator a set holds, by its kind's label and its name, such as "Chords (verse)".
pub fn listed_generator(setlist: &Setlist, name: &str) -> String {
    let kind = kind_of(setlist, name).map_or("", |entry| entry.label);
    named(labels::MSG_LISTED_GENERATOR, &[(fill::KIND, kind.into()), (fill::NAME, name.into())])
}

/// The generators a scene, a track or a clip lists, each by its kind and name, else none.
pub fn listed_generators(setlist: &Setlist, names: &[String]) -> String {
    let listed: Vec<String> = names.iter().map(|name| listed_generator(setlist, name)).collect();
    if listed.is_empty() {
        return llamatron_strings::marks::MSG_NONE_SHOWN.to_string();
    }
    listed.join(messages::MSG_LIST_JOIN)
}
