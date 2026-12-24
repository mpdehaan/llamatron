// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The generators a track, a scene or a clip lists after its built-in ones, on its More Generators tab: what it lists,
//! what it may list, one more listed, which Add asks for, and one taken out, which `Bksp` does.

use llamatron_core::data::Data;
use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::text::messages::MSG_ADD_GENERATOR_TITLE;
use llamatron_strings::text::window::ActionTitle;

use crate::addresses::addressed::AddressedObject as _;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::addresses::GeneratorOwner;
use crate::commands::dialog::{Answer, ChoiceRow, Dialog};
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::{FocusAfter, Outcome};
use crate::objects::generators::registry::{listed_generator, GeneratorEntry, GENERATOR_REGISTRY};
use crate::objects::naming::name_order;
use crate::objects::{clip, scene, track};
use crate::pages::lists::row_ids;

/// Add, on More Generators, where the holder has a generator to list: one chosen among those it may, by its kind and
/// name. The cursor then on its row.
pub static LIST_GENERATOR: Operation =
    Operation::asks_once(ActionTitle::ADD, generator_choice, Change::Edit(list_chosen));

/// `Bksp` on a row of More Generators: the generator of the row taken out of those the holder lists.
pub static UNLIST_GENERATOR: Operation = Operation::on_cell(unlist_generator);

/// The generators the holder may list, each by its kind and name.
fn generator_choice(scope: ReadScope<'_>, target: &Target) -> Result<Option<Dialog>, Refused> {
    let Some(holder) = GeneratorOwner::of_target(target) else { return Ok(None) };
    let rows = holder.offered(scope).into_iter().map(|name| {
        ChoiceRow::new(vec![listed_generator(scope.setlist(), &name)], Answer::Name(name))
    });
    Ok(Some(Dialog::choice(MSG_ADD_GENERATOR_TITLE, rows.collect())))
}

/// The generator chosen listed after those the holder lists, the cursor on its row; refused where the holder refuses
/// it.
fn list_chosen(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let (Some(holder), Some(Answer::Name(name))) =
        (GeneratorOwner::of_target(&request.target), request.answers.first())
    else {
        return Ok(Outcome::default());
    };
    holder.list_generator(scope, name)?;
    let Some(read) = scope.read_scope() else { return Ok(Outcome::default()) };
    let rows = holder.listed_rows(read);
    let last = row_ids(rows.iter().map(String::as_str)).pop();
    Ok(last.map_or_else(Outcome::default, |row| Outcome::at(FocusAfter::PageRow(row))))
}

/// The generator of a row of the holder's list, counted from 0, taken out of it; refused where the holder refuses it.
fn unlist_generator(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Target::Row { list, row } = &request.target else { return Ok(Outcome::default()) };
    let Some(holder) = GeneratorOwner::of_target(list) else { return Ok(Outcome::default()) };
    let mut names = holder.listed_in(scope);
    if *row < names.len() {
        names.remove(*row);
    }
    holder.write_listed(scope, names)?;
    Ok(Outcome::default())
}

impl GeneratorOwner {
    /// The names of the generators the holder lists, in its order.
    pub fn listed(&self, scope: ReadScope<'_>) -> Vec<String> {
        let stored = self.stored_generators(scope);
        let names = stored.as_ref().and_then(Data::as_list).unwrap_or_default();
        names.iter().filter_map(|name| name.as_str().map(str::to_string)).collect()
    }

    /// The rows of the holder's More Generators: each generator it lists by its kind and name, in its order.
    pub fn listed_rows(&self, scope: ReadScope<'_>) -> Vec<String> {
        let row = |name: String| listed_generator(scope.setlist(), &name);
        self.listed(scope).into_iter().map(row).collect()
    }

    /// The names the holder may list: every generator of the set of a kind its track suits, ordered by their kinds'
    /// labels and then their names.
    pub fn offered(&self, scope: ReadScope<'_>) -> Vec<String> {
        let mut found: Vec<(&str, String)> = Vec::new();
        for entry in self.suited_kinds(scope) {
            let names = scope.setlist().items(entry.section).iter().map(|(name, _)| name.clone());
            found.extend(names.map(|name| (entry.label, name)));
        }
        found.sort_by_key(|(label, name)| (name_order(label), name_order(name)));
        found.into_iter().map(|(_, name)| name).collect()
    }

    /// Whether there is a generator the holder may list.
    pub fn has_offered(&self, scope: ReadScope<'_>) -> bool {
        self.suited_kinds(scope).any(|entry| !scope.setlist().items(entry.section).is_empty())
    }

    /// The kinds of generator that suit the holder's track.
    fn suited_kinds(&self, scope: ReadScope<'_>) -> impl Iterator<Item = &'static GeneratorEntry> {
        let track = self.track_kind(scope.song());
        GENERATOR_REGISTRY.iter().filter(move |entry| track.suits(entry.name))
    }

    /// List a generator after those the holder lists; refused, nothing changed, where the holder refuses it.
    pub fn list_generator(&self, edited: &mut EditScope<'_>, name: &str) -> Result<(), Refused> {
        let mut names = self.listed_in(edited);
        names.push(name.to_string());
        self.write_listed(edited, names)
    }

    /// The names the holder lists in the set being edited.
    fn listed_in(&self, edited: &EditScope<'_>) -> Vec<String> {
        edited.read_scope().map_or_else(Vec::new, |scope| self.listed(scope))
    }

    /// The holder a request acts on.
    fn of_target(target: &Target) -> Option<&GeneratorOwner> {
        match target {
            Target::Generators(holder) => Some(holder),
            _ => None,
        }
    }

    /// Store the generators the holder lists.
    fn write_listed(&self, edited: &mut EditScope<'_>, names: Vec<String>) -> Result<(), Refused> {
        let value = Some(Data::List(names.into_iter().map(Data::Text).collect()));
        match self {
            GeneratorOwner::Track(held) => held.write(edited, track::GENERATORS.id(), value),
            GeneratorOwner::Scene(held) => held.write(edited, scene::GENERATORS.id(), value),
            GeneratorOwner::Clip(held) => held.write(edited, clip::GENERATORS.id(), value),
        }
    }
}
