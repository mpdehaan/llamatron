// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a list does to the items it shows, for every front end: the title of an item's rename, the kinds of generator
//! a list adds and which one holds a name, and what deleting an item asks or why it is refused.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::listing::ListActionKind;
use llamatron_model::addresses::listed_item::ListedItem;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::clip;
use llamatron_model::objects::generators::registry::{section_label, GENERATOR_REGISTRY};
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::setlist::uses::uses_of;
use llamatron_model::objects::setlist::{Setlist, UsedItemDeletion};
use llamatron_strings::{errors, legends, messages};

use crate::document::Document;
use crate::prelude::*;

/// The most uses a question or a refusal about a deletion lists before saying how many more there are.
const MAX_LISTED_USES: usize = 5;

/// The title of the box that renames an item, naming it by the name given, such as "Rename scale (minor)".
pub fn rename_prompt(item: &ListedItem, name: &str) -> String {
    let prompt = match item {
        ListedItem::Named { section, .. } => section_words(section).0,
        ListedItem::Track(_) => messages::MSG_RENAME_TRACK_PROMPT.to_string(),
        ListedItem::Scene(_) => messages::MSG_RENAME_SCENE_PROMPT.to_string(),
    };
    named(&prompt, &[(fill::NAME, name.into())])
}

/// The prompt renaming an item of a section and the words for one, each to be filled with its name: a scale's, a
/// pattern's, a groove's, a song's, or a generator's by its kind's label.
fn section_words(section: &str) -> (String, String) {
    match section {
        SetSectionWords::SCALES => {
            (messages::MSG_RENAME_SCALE_PROMPT.to_string(), legends::MSG_SCALE_WHAT.to_string())
        }
        SetSectionWords::PATTERNS => {
            (messages::MSG_RENAME_PATTERN_PROMPT.to_string(), legends::MSG_PATTERN_WHAT.to_string())
        }
        SetSectionWords::GROOVES => {
            (messages::MSG_RENAME_GROOVE_PROMPT.to_string(), legends::MSG_GROOVE_WHAT.to_string())
        }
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
    }
}

/// A kind of generator a list adds: its kind's name, the section of the set it goes in, and its label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListedGeneratorKind {
    pub kind: &'static str,
    pub section: &'static str,
    pub label: &'static str,
}

/// Every kind of generator, by their labels in the order of the alphabet.
pub fn generator_kinds() -> Vec<ListedGeneratorKind> {
    let mut kinds: Vec<ListedGeneratorKind> = GENERATOR_REGISTRY
        .iter()
        .map(|entry| ListedGeneratorKind {
            kind: entry.name,
            section: entry.section,
            label: entry.label,
        })
        .collect();
    kinds.sort_by_key(|kind| kind.label.to_lowercase());
    kinds
}

/// A new generator's name's word, from its kind's label: lower case, words joined by underscores.
fn suggested_word(label: &str) -> String {
    label.trim().to_lowercase().replace(' ', "_")
}

/// What deleting an item does: refused with the set's reason in a line; refused with lines saying why, such as the
/// uses of an item still used or a scene's being the song's last; or asked first, with the question and lines saying
/// what else goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Deletion {
    Refused(String),
    Explained(Vec<String>),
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
    /// The kind of generator the set holds by a name.
    pub fn generator_kind_of(&self, name: &str) -> Option<ListedGeneratorKind> {
        let setlist = self.setlist();
        generator_kinds()
            .into_iter()
            .find(|kind| setlist.items(kind.section).iter().any(|(found, _)| found == name))
    }

    /// Adds a new generator of a kind, named from its label; its name.
    pub fn add_listed_generator(&mut self, kind: &ListedGeneratorKind) -> Result<String, String> {
        let name = self.setlist().new_name(kind.section, &suggested_word(kind.label));
        self.add_generator(kind.section, &name)?;
        Ok(name)
    }

    /// What deleting an item does: a track's or a scene's as `track_deletion` and `scene_deletion` say, and a named
    /// item's as `named_deletion` says.
    pub fn deletion(&self, item: &ListedItem, is_playing: bool) -> Deletion {
        match item {
            ListedItem::Named { section, name } => self.named_deletion(section, name),
            ListedItem::Track(id) => self.track_deletion(*id, is_playing),
            ListedItem::Scene(id) => self.scene_deletion(*id, is_playing),
        }
    }

    /// Refused where it is the song's last scene, or has clips while the song plays; else asked, saying how many clips
    /// go with it.
    fn scene_deletion(&self, id: SceneId, is_playing: bool) -> Deletion {
        let song = self.song();
        let index = song.scene_index(id).unwrap_or_default();
        if let Some(refusal) = song.deletion_refusal(&ListedItem::Scene(id), is_playing) {
            return Deletion::Explained(vec![refusal.to_string()]);
        }
        let name = song.scene_name(index);
        let question = named(messages::MSG_DELETE_SCENE_QUESTION, &[(fill::NAME, name.into())]);
        let count = song.scenes().get(index).map_or(0, |scene| scene.clip_slots().len());
        Deletion::Asked { question, lines: also_deleted(count) }
    }

    /// Refused where it has clips while the song plays; else asked, saying how many clips go with it and how many clips
    /// stop grabbing it.
    fn track_deletion(&self, id: TrackId, is_playing: bool) -> Deletion {
        let song = self.song();
        if let Some(refusal) = song.deletion_refusal(&ListedItem::Track(id), is_playing) {
            return Deletion::Explained(vec![refusal.to_string()]);
        }
        let name = song.track_name(id);
        let question = named(messages::MSG_DELETE_TRACK_QUESTION, &[(fill::NAME, name.into())]);
        let mut lines = also_deleted(song.track_clip_count(id));
        let grabbing = song
            .scenes()
            .iter()
            .flat_map(|scene| scene.clip_slots())
            .filter(|(_, clip)| clip.own(&clip::GRAB_TRACK) == Some(id))
            .count();
        if grabbing > 0 {
            lines.push(named(messages::MSG_GRABBERS_STOP, &[(fill::COUNT, grabbing.into())]));
        }
        Deletion::Asked { question, lines }
    }

    /// Refused where the set refuses it, or where things use it and the set refuses deleting a used item; else asked
    /// first, naming the uses it is taken out of where the set takes it out.
    fn named_deletion(&self, section: &str, name: &str) -> Deletion {
        if let Some(refusal) = self.setlist().refusal(section, ListActionKind::Delete, Some(name)) {
            return Deletion::Refused(refusal.into_message());
        }
        let what = named(&section_words(section).1, &[(fill::NAME, name.into())]);
        let uses = uses_of(self.setlist(), section, name);
        if !uses.is_empty() && Setlist::deletion_of_used(section) == UsedItemDeletion::Refused {
            let heading = named(errors::ERR_STILL_USED, &[(fill::WHAT, what.as_str().into())]);
            return Deletion::Explained(uses_lines(heading, &uses));
        }
        let lines = if uses.is_empty() {
            Vec::new()
        } else {
            uses_lines(messages::MSG_TAKEN_OUT_OF.to_string(), &uses)
        };
        let question = named(messages::MSG_DELETE_QUESTION, &[(fill::WHAT, what.as_str().into())]);
        Deletion::Asked { question, lines }
    }
}

/// The line saying how many clips a deletion takes with it; none where it takes none.
fn also_deleted(count: usize) -> Vec<String> {
    (count > 0)
        .then(|| named(messages::MSG_ALSO_DELETES_CLIPS, &[(fill::COUNT, count.into())]))
        .into_iter()
        .collect()
}
