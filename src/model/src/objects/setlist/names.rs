// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names a list of a section shows, the names a new item of a section must differ from, a new item added under a
//! new name, and a copy of an item a list shows under a name of its own.

use llamatron_core::editing::listing::ListActionRequest;
use llamatron_core::editing::value_error::ValueError;
use llamatron_math::Rational;

use super::{generator_sections, Item, Setlist};
use crate::file::constants::file_format::SetSectionWords;
use crate::objects::choices::set_section::SetSection;
use crate::objects::groove::factory::{FactoryGroove, FACTORY_GROOVES};
use crate::objects::groove::Groove;
use crate::objects::naming::new_name;
use crate::objects::rename::step_kind;

impl Setlist {
    /// The names a list of a section shows: the items every set has, such as the factory grooves, then the set's own.
    pub fn names_of(&self, section: &str) -> Vec<String> {
        let built_in = built_in_items(section).iter().map(|(name, ..)| name.to_string());
        let own = self.items(section).iter().map(|(name, _)| name.clone());
        built_in.chain(own).collect()
    }

    /// The names a new item of a section must differ from: every generator's, since generators share their names, or
    /// else the section's.
    pub fn names_taken(&self, section: &str) -> Vec<String> {
        if step_kind(section).is_none() {
            return self.names_of(section);
        }
        generator_sections().flat_map(|each| self.names_of(each)).collect()
    }

    /// A new item's name for a section, counted up from a word.
    pub fn new_name(&self, section: &str, word: &str) -> String {
        new_name(word, &self.names_taken(section))
    }

    /// Adds an item at the end of its section under a new name counted up from a word; the new name.
    pub fn add_new(&mut self, section: &str, word: &str, item: Item) -> Result<String, ValueError> {
        let name = self.new_name(section, word);
        self.add_item(section, &name, item)?;
        Ok(name)
    }

    /// Copies an item a list of a section shows, one every set has or the set's own, under a name made from its own;
    /// the copy's name.
    pub fn copy_listed(&mut self, section: &str, name: &str) -> Result<String, ValueError> {
        let new = SetSection::copy_mark_of(section).copy_name(name, &self.names_taken(section));
        match built_in_items(section).iter().find(|(each, ..)| *each == name) {
            Some((_, cells, length)) => {
                let groove = Groove::of_cells(cells, Rational::new(length.0, length.1))?;
                self.add_item(section, &new, Item::Groove(groove))?;
            }
            None => {
                self.perform(section, ListActionRequest::Copy { name, new: &new })?;
            }
        }
        Ok(new)
    }
}

/// The items of a section every set has: the factory grooves.
fn built_in_items(section: &str) -> &'static [FactoryGroove] {
    match section {
        SetSectionWords::GROOVES => FACTORY_GROOVES,
        _ => &[],
    }
}
