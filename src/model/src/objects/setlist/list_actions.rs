// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a list of a set's section can do to the section's items, when the set refuses it, and the one door each action
//! is done through.

use llamatron_core::editing::listing::{ListAction, ListActionKind, ListActionRequest};
use llamatron_core::editing::value_error::ValueError;
use llamatron_strings::errors;
use llamatron_strings::text::messages::{MSG_DELETE_PATTERN_TITLE, MSG_DELETE_SONG_TITLE};

use super::Setlist;
use crate::file::constants::file_format::SetSectionWords;

/// What deleting an item that something uses does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsedItemDeletion {
    /// Refused until nothing uses the item.
    Refused,
    /// The item is taken out of everything that uses it, the question counting what does.
    TakenOut,
}

/// Every action, in the order a page offers them: a list adds at its end, and renames, copies, deletes, moves and
/// sorts its items.
static EVERY_ACTION: [ListAction<Setlist>; 6] = [
    ListAction::allowed(ListActionKind::Add),
    ListAction::allowed(ListActionKind::Rename),
    ListAction::allowed(ListActionKind::Copy),
    ListAction::allowed(ListActionKind::Delete),
    ListAction::allowed(ListActionKind::Move),
    ListAction::allowed(ListActionKind::Sort),
];

/// A song's, where the last song is never deleted, because every page works on the current one.
static SONG_ACTIONS: [ListAction<Setlist>; 6] = [
    ListAction::allowed(ListActionKind::Add),
    ListAction::allowed(ListActionKind::Rename),
    ListAction::allowed(ListActionKind::Copy),
    ListAction { kind: ListActionKind::Delete, refused: last_song },
    ListAction::allowed(ListActionKind::Move),
    ListAction::allowed(ListActionKind::Sort),
];

/// A pattern's, where a pattern is added into its group by its page, never at the list's end.
static PATTERN_ACTIONS: [ListAction<Setlist>; 5] = [
    ListAction::allowed(ListActionKind::Rename),
    ListAction::allowed(ListActionKind::Copy),
    ListAction::allowed(ListActionKind::Delete),
    ListAction::allowed(ListActionKind::Move),
    ListAction::allowed(ListActionKind::Sort),
];

fn last_song(set: &Setlist, _song: Option<&str>) -> Option<ValueError> {
    let is_last = set.song_names().len() <= 1;
    is_last.then(|| ValueError::new(errors::ERR_LAST_SONG_SHOWN.to_string()))
}

impl Setlist {
    /// What a list of a section can do to its items.
    pub fn actions(section: &str) -> &'static [ListAction<Setlist>] {
        match section {
            SetSectionWords::SONGS => &SONG_ACTIONS,
            SetSectionWords::PATTERNS => &PATTERN_ACTIONS,
            _ => &EVERY_ACTION,
        }
    }

    /// What a list of a section offers to do to an item: a copy of anything the section shows, such as a factory
    /// groove, and the rest only to an item the set holds.
    pub fn actions_on(&self, section: &str, name: &str) -> Vec<ListActionKind> {
        let is_held = self.item(section, name).is_some();
        let is_shown = is_held || self.names_of(section).iter().any(|each| each == name);
        let offered = |kind: &ListActionKind| match kind {
            ListActionKind::Add => false,
            ListActionKind::Copy => is_shown,
            _ => is_held,
        };
        Setlist::actions(section).iter().map(|action| action.kind).filter(offered).collect()
    }

    /// What deleting an item of a section that something uses does: a pattern is taken out of the clips that play it,
    /// and anything else is refused until nothing uses it. An item nothing uses is deleted without a question. A pattern is used where a clip of any song plays it: the patterns every song shares (Global) are not built yet,
    /// so no pattern is used by being global.
    pub fn deletion_of_used(section: &str) -> UsedItemDeletion {
        match section {
            SetSectionWords::PATTERNS => UsedItemDeletion::TakenOut,
            _ => UsedItemDeletion::Refused,
        }
    }

    /// Whether an item of a section that nothing uses is asked about before it is deleted: a song is, which contains a
    /// whole arrangement; an unused item of the sidebar's lists goes without a question.
    pub fn is_unused_deletion_asked(section: &str) -> bool {
        section == SetSectionWords::SONGS
    }

    /// The title of the question whether to delete an item of a section: a pattern's, else a song's.
    pub fn deletion_title(section: &str) -> &'static str {
        match section {
            SetSectionWords::PATTERNS => MSG_DELETE_PATTERN_TITLE,
            _ => MSG_DELETE_SONG_TITLE,
        }
    }

    /// Whether a list of a section offers an action.
    pub fn offers(section: &str, kind: ListActionKind) -> bool {
        Setlist::actions(section).iter().any(|action| action.kind == kind)
    }

    /// Why the set refuses an action on an item of a section; none where it takes it.
    pub fn refusal(
        &self,
        section: &str,
        kind: ListActionKind,
        name: Option<&str>,
    ) -> Option<ValueError> {
        let action = Setlist::actions(section).iter().find(|action| action.kind == kind)?;
        (action.refused)(self, name)
    }

    /// Does an action on a section's items, unless the set refuses it; whether the set changed.
    pub fn perform(
        &mut self,
        section: &str,
        request: ListActionRequest<'_>,
    ) -> Result<bool, ValueError> {
        if let Some(refusal) = self.refusal(section, request.kind(), request.name()) {
            return Err(refusal);
        }
        match request {
            ListActionRequest::Rename { name, new } => self.rename_item(section, name, new)?,
            ListActionRequest::Copy { name, new } => self.copy_item(section, name, new),
            ListActionRequest::Move { place, offset } => {
                return Ok(self.move_item(section, place, offset))
            }
            ListActionRequest::Sort => self.sort_section(section),
            ListActionRequest::Delete { name } => self.remove_item(section, name)?,
        }
        Ok(true)
    }
}
