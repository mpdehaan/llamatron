// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A new generator added to the set, and the operation that asks its kind and adds one named from it.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::text::messages::MSG_NEW_GENERATOR_KIND_TITLE;
use llamatron_strings::text::window::ActionTitle;

use crate::addresses::scope::{EditScope, ReadScope};
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::{FocusAfter, Outcome};
use crate::commands::prompt::{Answer, Choice, ChoiceRow};
use crate::objects::generators::arp::{self, ArpOrder};
use crate::objects::generators::constants::generators;
use crate::objects::generators::registry::{kinds_by_label, GeneratorEntry, GENERATOR_REGISTRY};
use crate::objects::generators::GeneratorSettings;
use crate::objects::setlist::{Item, Setlist};

impl Setlist {
    /// Adds a new generator of a kind at its defaults, a new Arp playing up; refused where one of its kind has the name.
    pub fn add_generator(&mut self, kind: &GeneratorEntry, name: &str) -> Result<(), Refused> {
        let mut settings = GeneratorSettings::of_checked(kind.name, &Data::Map(Vec::new()));
        if kind.section == generators::ARPS {
            settings.set(&arp::ORDER, Some(ArpOrder::Up))?;
        }
        Ok(self.add_item(kind.section, name, Item::Generator(settings))?)
    }
}

/// Add, on the Generators list: the kind chosen among every kind by its label; a generator of it added, named from its
/// label, its row then under the cursor and its page open.
pub static ADD_GENERATOR: Operation =
    Operation::chooses_once(ActionTitle::ADD, kind_choice, Change::Edit(add_chosen_kind));

/// Every kind of generator to choose, by its label in the order of the alphabet.
fn kind_choice(_: ReadScope<'_>, _: &Target) -> Result<Option<Choice>, Refused> {
    let rows = kinds_by_label().into_iter().map(|kind| ChoiceRow {
        cells: vec![kind.label.to_string()],
        answer: Answer::Word(kind.name),
    });
    Ok(Some(Choice::new(MSG_NEW_GENERATOR_KIND_TITLE, rows.collect())))
}

/// A generator of the kind chosen added, named from its label made a word: lower case, words joined by underscores.
fn add_chosen_kind(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Some(Answer::Word(chosen)) = request.answers.first() else {
        return Ok(Outcome::default());
    };
    let Some(kind) = GENERATOR_REGISTRY.iter().find(|kind| kind.name == *chosen) else {
        return Ok(Outcome::default());
    };
    let word = kind.label.trim().to_lowercase().replace(' ', "_");
    let name = scope.setlist.new_name(kind.section, &word);
    scope.setlist.add_generator(kind, &name)?;
    Ok(Outcome::at(FocusAfter::NewRow(name)))
}
