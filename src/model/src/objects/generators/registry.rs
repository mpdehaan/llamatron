// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The generator kinds the model knows: each one's name, its section of a set, and where its built-in one runs.
use llamatron_core::editing::described::ObjectLayout;
use llamatron_strings::{fill, labels, messages, named};

use crate::addresses::generator_address::GeneratorAddress;
use crate::addresses::scope::ReadScope;
use crate::objects::generators::constants::generators;
use crate::objects::generators::{
    accompaniment, arp, chords, hocket, musician, phrasing, shapes, timing, GeneratorSettings,
    GeneratorSettingsContext,
};
use crate::objects::setlist::Setlist;
use crate::pages::musician_table::musician_table;
use crate::pages::page_tab::PageTable;

/// A generator kind as the model knows it: its name, its section of a set, where its built-in one runs, or None, its
/// layout, and the table its tab shows, where it declares one.
#[derive(Clone, Copy, Debug)]
pub struct GeneratorEntry {
    pub name: &'static str,
    pub section: &'static str,
    pub built_in_place: Option<i64>,
    /// The name a page shows the kind by, such as Chords.
    pub label: &'static str,
    /// The word an undo's message names one of the kind by.
    pub changed_word: &'static str,
    /// What one of the kind does with its settings as they are, in one sentence, as its tab tells a person.
    pub(crate) info: fn(&GeneratorSettings) -> &'static str,
    /// Its settings in its file's order and where its page places them.
    pub(crate) layout: fn() -> ObjectLayout<GeneratorSettings, GeneratorSettingsContext>,
    /// The settings it had in earlier versions and has no more, by their keys, which a file holding one is refused for.
    pub(crate) removed_settings: &'static [&'static str],
    /// The table its tab shows under its columns, where it declares one, such as a Musician's sections.
    pub(crate) table: Option<GeneratorTable>,
}

/// The table a generator's tab shows, where it stands; None where it has no rows there.
pub(crate) type GeneratorTable = fn(ReadScope<'_>, &GeneratorAddress) -> Option<PageTable>;

pub static GENERATOR_REGISTRY: &[GeneratorEntry] = &[
    GeneratorEntry {
        name: generators::ARP,
        section: generators::ARPS,
        built_in_place: Some(20),
        label: arp::MSG_LABEL,
        changed_word: arp::MSG_CHANGED_WORD,
        info: |_| arp::MSG_INFO,
        layout: arp::layout,
        removed_settings: &[],
        table: None,
    },
    GeneratorEntry {
        name: generators::CHORDS,
        section: generators::CHORDS,
        built_in_place: Some(10),
        label: chords::MSG_LABEL,
        changed_word: chords::MSG_CHANGED_WORD,
        info: chords::info,
        layout: chords::layout,
        removed_settings: &[],
        table: None,
    },
    GeneratorEntry {
        name: generators::ACCOMPANIMENT,
        section: generators::ACCOMPANIMENTS,
        built_in_place: Some(30),
        label: accompaniment::MSG_LABEL,
        changed_word: accompaniment::MSG_CHANGED_WORD,
        info: accompaniment::info,
        layout: accompaniment::layout,
        removed_settings: &[],
        table: None,
    },
    GeneratorEntry {
        name: generators::HOCKET,
        section: generators::HOCKETS,
        built_in_place: None,
        label: hocket::MSG_LABEL,
        changed_word: hocket::MSG_CHANGED_WORD,
        info: |_| hocket::MSG_INFO,
        layout: hocket::layout,
        removed_settings: &[],
        table: None,
    },
    GeneratorEntry {
        name: generators::MUSICIAN,
        section: generators::MUSICIANS,
        built_in_place: Some(40),
        label: musician::MSG_LABEL,
        changed_word: musician::MSG_CHANGED_WORD,
        info: |_| musician::MSG_INFO,
        layout: musician::layout,
        removed_settings: musician::REMOVED_SETTINGS,
        table: Some(musician_table),
    },
    GeneratorEntry {
        name: generators::PHRASING,
        section: generators::PHRASINGS,
        built_in_place: Some(70),
        label: phrasing::MSG_LABEL,
        changed_word: phrasing::MSG_CHANGED_WORD,
        info: |_| phrasing::MSG_INFO,
        layout: phrasing::layout,
        removed_settings: &[],
        table: None,
    },
    GeneratorEntry {
        name: generators::SHAPES,
        section: generators::SHAPES,
        built_in_place: None,
        label: shapes::MSG_LABEL,
        changed_word: shapes::MSG_CHANGED_WORD,
        info: |_| shapes::MSG_INFO,
        layout: shapes::layout,
        removed_settings: &[],
        table: None,
    },
    GeneratorEntry {
        name: generators::TIMING,
        section: generators::TIMINGS,
        built_in_place: Some(60),
        label: timing::MSG_LABEL,
        changed_word: timing::MSG_CHANGED_WORD,
        info: |_| timing::MSG_INFO,
        layout: timing::layout,
        removed_settings: &[],
        table: None,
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
