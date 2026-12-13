// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The order the Generators page lists the set's generators and chains in: the steps the set's Generator order names, in
//! its order, then every other generator and chain section by section, as the file writes them; and a move or a sort of
//! that list, which writes the whole order.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::listing::move_in_list;
use llamatron_core::editing::value_error::ValueError;

use super::{generator_sections, Setlist, GENERATOR_ORDER};
use crate::file::constants::file_format::{FileLayout, SetSectionWords};
use crate::objects::named_list::sort_named;
use crate::objects::rename::step_kind;
use crate::schema::tables::generator_registry::GENERATOR_REGISTRY;

/// A step of the Generators page's order: a generator's kind, or chain, mapped to its name.
pub(super) fn order_step(kind: &str, name: &str) -> Data {
    Data::Map(vec![(Data::text(kind), Data::text(name))])
}

/// The section of the items a step's kind names.
fn section_of_kind(kind: &str) -> Option<&'static str> {
    if kind == FileLayout::CHAIN {
        return Some(SetSectionWords::CHAINS);
    }
    GENERATOR_REGISTRY.iter().find(|entry| entry.name == kind).map(|entry| entry.section)
}

impl Setlist {
    /// Every generator and chain by name, with its section, in the Generators page's order.
    pub fn generators_in_order(&self) -> Vec<(String, &'static str)> {
        let order = self.own(&GENERATOR_ORDER);
        let steps = order.as_ref().and_then(Data::as_list).unwrap_or(&[]);
        let ordered = steps.iter().filter_map(|step| self.generator_of_step(step));
        let every = generator_sections().flat_map(|section| {
            self.items(section).iter().map(move |(name, _)| (name.clone(), section))
        });
        let mut listed: Vec<(String, &'static str)> = Vec::new();
        for generator in ordered.chain(every) {
            if !listed.contains(&generator) {
                listed.push(generator);
            }
        }
        listed
    }

    /// The generator or chain a step names, by name with its section; none where the set holds no such item.
    fn generator_of_step(&self, step: &Data) -> Option<(String, &'static str)> {
        let [(Data::Text(kind), Data::Text(name))] = step.as_map()? else {
            return None;
        };
        let section = section_of_kind(kind)?;
        self.item(section, name).map(|_| (name.clone(), section))
    }

    /// The names of the list an item of a section stands in, in its order: every generator and chain, in the Generators
    /// page's order, for one of theirs; the section's own items for any other.
    pub fn listed_names(&self, section: &str) -> Vec<String> {
        if step_kind(section).is_none() {
            return self.items(section).iter().map(|(name, _)| name.clone()).collect();
        }
        self.generators_in_order().into_iter().map(|(name, _)| name).collect()
    }

    /// Moves the item at a place of the list a section's item stands in up or down it; false where it would pass either
    /// end.
    pub(super) fn move_listed(
        &mut self,
        section: &str,
        place: usize,
        offset: i64,
    ) -> Result<bool, ValueError> {
        if step_kind(section).is_none() {
            return Ok(self.move_item(section, place, offset));
        }
        let mut listed = self.generators_in_order();
        let moved = move_in_list(&mut listed, place, offset);
        if moved {
            self.write_generator_order(&listed)?;
        }
        Ok(moved)
    }

    /// Sorts the list a section's item stands in by name for good.
    pub(super) fn sort_listed(&mut self, section: &str) -> Result<(), ValueError> {
        if step_kind(section).is_none() {
            self.sort_section(section);
            return Ok(());
        }
        let mut listed = self.generators_in_order();
        sort_named(&mut listed);
        self.write_generator_order(&listed)
    }

    fn write_generator_order(
        &mut self,
        listed: &[(String, &'static str)],
    ) -> Result<(), ValueError> {
        let step = |(name, section): &(String, &str)| Some(order_step(step_kind(section)?, name));
        let steps = listed.iter().filter_map(step).collect();
        self.set(&GENERATOR_ORDER, Some(Data::List(steps)))
    }
}
