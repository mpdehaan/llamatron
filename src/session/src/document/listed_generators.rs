// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The generators a track, a scene or a clip lists after its built-in ones, on its More Generators tab: what it lists,
//! what it may list, and one more listed.

use llamatron_core::data::Data;
use llamatron_core::editing::refused::Refused;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::naming::name_order;
use llamatron_model::objects::{clip, scene, track};
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_strings::labels;

use crate::document::addressed::AddressedObject as _;
use crate::document::addresses::GeneratorOwner;
use crate::document::list_edits::generator_label;
use crate::document::Document;

impl GeneratorOwner {
    /// The names of the generators and chains the holder lists, in its order.
    pub fn listed(&self, document: &Document) -> Vec<String> {
        let chains = self.chains(document);
        let names = chains.as_ref().and_then(Data::as_list).unwrap_or_default();
        names.iter().filter_map(|name| name.as_str().map(str::to_string)).collect()
    }

    /// The names the holder may list: every generator of the set of a kind its track suits, and every chain, ordered
    /// by their kinds' labels and then their names.
    pub fn offered(&self, document: &Document) -> Vec<String> {
        let setlist = document.setlist();
        let track = self.track_kind(document.song());
        let mut found: Vec<(&str, String)> = Vec::new();
        for entry in GENERATOR_REGISTRY.iter().filter(|entry| track.suits(entry.name)) {
            let names = setlist.items(entry.section).iter().map(|(name, _)| name.clone());
            found.extend(names.map(|name| (generator_label(entry.name), name)));
        }
        let chains = setlist.items(SetSectionWords::CHAINS).iter().map(|(name, _)| name.clone());
        found.extend(chains.map(|name| (labels::MSG_CHAIN_LABEL, name)));
        found.sort_by_key(|(label, name)| (name_order(label), name_order(name)));
        found.into_iter().map(|(_, name)| name).collect()
    }

    /// List a generator or a chain after those the holder lists; refused, nothing changed, where the holder refuses it.
    pub fn list_generator(&self, document: &mut Document, name: &str) -> Result<(), Refused> {
        let mut names = self.listed(document);
        names.push(name.to_string());
        self.write_listed(document, names)
    }

    /// Take the generator or chain at a place, counted from 0, out of those the holder lists.
    pub fn unlist_generator(&self, document: &mut Document, place: usize) -> Result<(), Refused> {
        let mut names = self.listed(document);
        if place < names.len() {
            names.remove(place);
        }
        self.write_listed(document, names)
    }

    /// Store the generators and chains the holder lists.
    fn write_listed(&self, document: &mut Document, names: Vec<String>) -> Result<(), Refused> {
        let value = Some(Data::List(names.into_iter().map(Data::Text).collect()));
        match self {
            GeneratorOwner::Track(held) => held.write(document, track::CHAINS.id(), value),
            GeneratorOwner::Scene(held) => held.write(document, scene::CHAINS.id(), value),
            GeneratorOwner::Clip(held) => held.write(document, clip::CHAINS.id(), value),
        }
    }
}
