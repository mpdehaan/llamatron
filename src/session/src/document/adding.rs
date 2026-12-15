// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Adds generators, scales and grooves to the set.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_model::file::constants::file_format::{ChordQualityWords, SetSectionWords};
use llamatron_model::objects::generators::arp::{self, ArpOrder};
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::registry::{GeneratorEntry, GENERATOR_REGISTRY};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::groove::Groove;
use llamatron_model::objects::scale::NamedScale;
use llamatron_model::objects::setlist::Item;
use llamatron_strings::errors;

use crate::document::Document;
use crate::prelude::*;

const NEW_SCALE_ROOT: &str = "C";
const NEW_GROOVE_CELL_COUNT: usize = 16;

/// A new generator of a section's kind, at its defaults, a new Arp playing up; None for a section of no generator kind.
fn new_generator(section: &str) -> Option<GeneratorSettings> {
    let entry = GENERATOR_REGISTRY.iter().find(|entry| entry.section == section)?;
    let mut settings = GeneratorSettings::of_kind(entry.name)?;
    if section == generators::ARPS {
        settings.set(&arp::ORDER, Some(ArpOrder::Up)).ok()?;
    }
    Some(settings)
}

/// A new generator's name's word, from its kind's label: lower case, words joined by underscores.
fn suggested_word(label: &str) -> String {
    label.trim().to_lowercase().replace(' ', "_")
}

impl Document {
    /// Adds a new generator of a kind, named from its label; its name.
    pub fn add_listed_generator(&mut self, kind: &GeneratorEntry) -> Result<String, Refused> {
        let name = self.setlist().new_name(kind.section, &suggested_word(kind.label));
        self.add_generator(kind.section, &name)?;
        Ok(name)
    }

    /// Adds a new generator of a section's kind at its defaults, a new Arp playing up.
    pub fn add_generator(&mut self, section: &str, name: &str) -> Result<(), Refused> {
        let Some(settings) = new_generator(section) else {
            let words = [(fill::KIND, section.into()), (fill::NAME, name.into())];
            return Err(Refused::said(named(errors::ERR_NO_SUCH_GENERATOR_OF_KIND, &words)));
        };
        self.add_item(section, name, Item::Generator(settings))
    }

    /// Adds an item to a section of the set, as one step of its history; refused where an item of the section has
    /// the name.
    pub fn add_item(&mut self, section: &str, name: &str, item: Item) -> Result<(), Refused> {
        Ok(self.change_set_in(|scope| scope.setlist.add_item(section, name, item))?)
    }

    pub fn add_scale(&mut self, name: &str) -> Result<(), Refused> {
        let scale = NamedScale::of(NEW_SCALE_ROOT, ChordQualityWords::MAJOR)?;
        self.add_item(SetSectionWords::SCALES, name, Item::Scale(scale))
    }

    /// Adds a new groove of straight cells.
    pub fn add_groove(&mut self, name: &str) -> Result<(), Refused> {
        let groove = Groove::straight(NEW_GROOVE_CELL_COUNT)?;
        self.add_item(SetSectionWords::GROOVES, name, Item::Groove(groove))
    }
}
