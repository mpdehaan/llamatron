// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a list does to the set's items, for every front end: the words for an item of a section, the kinds of
//! generator a list adds and which one holds a name, what deleting an item asks or why it is refused, and an item
//! carried past the row next to it.

use llamatron_core::editing::listing::ListActionKind;
use llamatron_model::file::constants::file_format::{SetSectionWords, CHAIN_KIND};
use llamatron_model::objects::setlist::uses::uses_of;
use llamatron_model::objects::setlist::{Setlist, UsedItemDeletion};
use llamatron_model::schema::tables::generator_registry::{section_label, GENERATOR_REGISTRY};
use llamatron_strings::{errors, legends, messages};

use crate::document::Document;
use crate::prelude::*;

/// The most uses a question or a refusal about a deletion lists before saying how many more there are.
const MAX_LISTED_USES: usize = 5;

/// The section of a list's items, the prompt that renames one and the words for one, each text filling in its name.
pub struct ItemWords {
    pub section: &'static str,
    pub rename_prompt: String,
    pub what: String,
}

impl ItemWords {
    /// The words for an item of a section a list shows: a scale, a pattern, a groove, a song, or a generator or chain
    /// by its kind's label.
    pub fn of(section: &'static str) -> ItemWords {
        let (rename_prompt, what) = match section {
            SetSectionWords::SCALES => {
                (messages::MSG_RENAME_SCALE_PROMPT.to_string(), legends::MSG_SCALE_WHAT.to_string())
            }
            SetSectionWords::PATTERNS => (
                messages::MSG_RENAME_PATTERN_PROMPT.to_string(),
                legends::MSG_PATTERN_WHAT.to_string(),
            ),
            SetSectionWords::GROOVES => (
                messages::MSG_RENAME_GROOVE_PROMPT.to_string(),
                legends::MSG_GROOVE_WHAT.to_string(),
            ),
            SetSectionWords::SONGS => {
                (messages::MSG_RENAME_SONG_PROMPT.to_string(), legends::MSG_SONG_WHAT.to_string())
            }
            _ => {
                let label = [(fill::LABEL, section_label(section).into())];
                (
                    named(messages::MSG_RENAME_GENERATOR_PROMPT, &label),
                    named(legends::MSG_GENERATOR_WHAT, &label),
                )
            }
        };
        ItemWords { section, rename_prompt, what }
    }

    /// The words for an item by its name, such as "scale (minor)".
    pub fn what_of(&self, name: &str) -> String {
        named(&self.what, &[(fill::NAME, name.into())])
    }
}

/// A kind of generator a list adds, or a chain: its kind's name, the section of the set it goes in, and its label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListedGeneratorKind {
    pub kind: &'static str,
    pub section: &'static str,
    pub label: &'static str,
}

/// Every kind of generator and the chain, by their labels in the order of the alphabet.
pub fn generator_kinds() -> Vec<ListedGeneratorKind> {
    let mut kinds: Vec<ListedGeneratorKind> = GENERATOR_REGISTRY
        .iter()
        .map(|entry| ListedGeneratorKind {
            kind: entry.name,
            section: entry.section,
            label: entry.label,
        })
        .collect();
    let chain = SetSectionWords::CHAINS;
    kinds.push(ListedGeneratorKind {
        kind: CHAIN_KIND,
        section: chain,
        label: section_label(chain),
    });
    kinds.sort_by_key(|kind| kind.label.to_lowercase());
    kinds
}

/// The label of a kind of generator, or the chain's for any other kind.
pub fn generator_label(kind: &str) -> &'static str {
    let entry = generator_kinds().into_iter().find(|listed| listed.kind == kind);
    entry.map_or(section_label(SetSectionWords::CHAINS), |listed| listed.label)
}

/// A new generator's name's word, from its kind's label: lower case, words joined by underscores.
fn suggested_word(label: &str) -> String {
    label.trim().to_lowercase().replace(' ', "_")
}

/// What deleting an item does: refused with the set's reason; refused because things use it, by lines naming them;
/// or asked first, with the question and lines naming the uses it is taken out of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Deletion {
    Refused(String),
    StillUsed(Vec<String>),
    Asked { question: String, lines: Vec<String> },
}

/// A line saying what the uses are, then the first of them, then how many more there are.
fn uses_lines(heading: String, uses: &[String]) -> Vec<String> {
    let mut lines = vec![heading];
    lines.extend(uses.iter().take(MAX_LISTED_USES).cloned());
    if uses.len() > MAX_LISTED_USES {
        let more = uses.len() - MAX_LISTED_USES;
        lines.push(named(errors::ERR_AND_MORE, &[(fill::COUNT, more.into())]));
    }
    lines
}

impl Document {
    /// The kind of generator, or the chain, the set holds by a name.
    pub fn generator_kind_of(&self, name: &str) -> Option<ListedGeneratorKind> {
        let setlist = self.setlist();
        generator_kinds()
            .into_iter()
            .find(|kind| setlist.items(kind.section).iter().any(|(found, _)| found == name))
    }

    /// Adds a new generator of a kind, or a new chain, named from its label; its name.
    pub fn add_listed_generator(&mut self, kind: &ListedGeneratorKind) -> Result<String, String> {
        let name = self.new_name(kind.section, &suggested_word(kind.label));
        self.add_generator(kind.section, &name)?;
        Ok(name)
    }

    /// What deleting an item of a section does: refused where the set refuses it, or where things use it and the set
    /// refuses deleting a used item; else asked first, naming the uses it is taken out of where the set takes it out.
    pub fn deletion(&self, words: &ItemWords, name: &str) -> Deletion {
        let section = words.section;
        if let Some(refusal) = self.setlist().refusal(section, ListActionKind::Delete, Some(name)) {
            return Deletion::Refused(refusal.into_message());
        }
        let what = words.what_of(name);
        let uses = uses_of(self.setlist(), section, name);
        if !uses.is_empty() && Setlist::deletion_of_used(section) == UsedItemDeletion::Refused {
            let heading = named(errors::ERR_STILL_USED, &[(fill::WHAT, what.as_str().into())]);
            return Deletion::StillUsed(uses_lines(heading, &uses));
        }
        let lines = if uses.is_empty() {
            Vec::new()
        } else {
            uses_lines(messages::MSG_TAKEN_OUT_OF.to_string(), &uses)
        };
        let question = named(messages::MSG_DELETE_QUESTION, &[(fill::WHAT, what.as_str().into())]);
        Deletion::Asked { question, lines }
    }

    /// Carries an item to the place, in the list the set keeps it in, of the row next to it, so that it passes that
    /// row alone where a list shows only some of the section, as a group of patterns does; refused where either row is
    /// not an item the set holds, as a factory groove is not. Whether it moved.
    pub fn move_past(&mut self, section: &str, name: &str, neighbour: &str) -> bool {
        let names = self.setlist().listed_names(section);
        let place_of = |wanted: &str| names.iter().position(|each| each == wanted);
        let (Some(own), Some(target)) = (place_of(name), place_of(neighbour)) else {
            return false;
        };
        let offset =
            i64::try_from(target).unwrap_or_default() - i64::try_from(own).unwrap_or_default();
        self.move_named(section, own, offset)
    }
}
