// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sections of a new song as the Form tab lists them: each one's item, the edits of the list with what they say, and
//! which section differs between two songs.

use llamatron_core::editing::listing::ListActionKind;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::commands::outcome::{FocusAfter, Outcome, Status};
use llamatron_model::commands::pending_items::{ChangedItem, PendingItemEdit};
use llamatron_model::pages::page_tab::TabItemId;
use llamatron_strings::text::fill;
use llamatron_strings::{messages, named};

use crate::choices::own_form::SectionRequest;
use crate::choices::section::ChosenSection;
use crate::constants::tabs::FORM_TAB;
use crate::new_song::NewSong;

/// The item of the section at a place: its key is the place, so that the item a list's edit leaves is found by it.
pub(super) fn section_item(place: usize) -> TabItemId {
    TabItemId { tab: FORM_TAB, key: place.to_string() }
}

/// A text naming a section.
fn about(text: &str, name: &str) -> String {
    named(text, &[(fill::NAME, name.into())])
}

/// The place of the section one form has and another does not have there: the one added to or deleted from the shorter,
/// or, of two as long, the one moved, where the first has it; none for two forms that differ in the settings of one
/// section, or not at all.
fn place_apart(form: &[ChosenSection], other: &[ChosenSection]) -> Option<usize> {
    let is_apart = |place: &usize| form[*place] != other[*place];
    let common = form.len().min(other.len());
    let first = (0..common).find(is_apart);
    if form.len() != other.len() {
        return Some(first.unwrap_or(common));
    }
    let (first, last) = (first?, (0..common).rfind(is_apart)?);
    // The sections between close up by one place where the first of them went down past the rest.
    let is_moved_down = form[first..last] == other[first + 1..=last];
    Some(if is_moved_down { last } else { first })
}

impl NewSong {
    /// The place of the section an item is; none for the song's own item, and for one of another tab.
    pub(super) fn section_place(&self, item: &TabItemId) -> Option<usize> {
        let place = item.key.parse().ok().filter(|_| item.tab == FORM_TAB)?;
        (place < self.charts.form().len()).then_some(place)
    }

    /// The name of the section at a place, such as "verse 2".
    fn section_name(&self, place: usize) -> Option<String> {
        Some(self.charts.chosen().sections.get(place)?.numbered_name())
    }

    /// The words for a section in a question.
    pub(super) fn section_words(&self, place: usize) -> Option<String> {
        Some(about(messages::MSG_WIZARD_SECTION_WHAT, &self.section_name(place)?))
    }

    /// Why no section can be deleted; none where one can.
    pub(super) fn section_deletion_refusal(&self) -> Option<ValueError> {
        self.choices.form_refusal(self.charts.chosen(), ListActionKind::Delete)
    }

    /// An edit of the list at an item, a section added like the last where the item is the song's own; the cursor then on
    /// the section added, copied or moved, or on the one now at a deleted one's place.
    pub(super) fn edit_sections(
        &mut self,
        item: &TabItemId,
        edit: PendingItemEdit<'_>,
    ) -> Result<Outcome, Refused> {
        let place = self.section_place(item);
        let named_before = place.and_then(|place| self.section_name(place));
        let Some(request) = self.section_request(place, edit) else {
            return Ok(Outcome::default());
        };
        let Some(left) = self.choices.perform_on_form(self.charts.chosen(), request)? else {
            return Ok(Outcome::default());
        };
        self.write_charts();
        let shown = left.min(self.charts.form().len().saturating_sub(1));
        let said = match edit {
            PendingItemEdit::Add => {
                self.section_name(shown).zip(Some(messages::MSG_WIZARD_SECTION_ADDED))
            }
            PendingItemEdit::Copy => named_before.zip(Some(messages::MSG_WIZARD_SECTION_COPIED)),
            PendingItemEdit::Delete => named_before.zip(Some(messages::MSG_WIZARD_SECTION_DELETED)),
            PendingItemEdit::MoveOnto(_) => None,
        };
        let status = said.map(|(name, message)| Status::Told(about(message, &name)));
        Ok(Outcome { status, ..Outcome::at(FocusAfter::TabItem(section_item(shown))) })
    }

    /// An edit of the list at the section of a place, as the form does it; none for one moved to where no section
    /// is.
    fn section_request(
        &self,
        place: Option<usize>,
        edit: PendingItemEdit<'_>,
    ) -> Option<SectionRequest> {
        let request = |kind| Some(SectionRequest::at(kind, place.unwrap_or(usize::MAX)));
        match edit {
            PendingItemEdit::Add => request(ListActionKind::Add),
            PendingItemEdit::Copy => request(ListActionKind::Copy),
            PendingItemEdit::Delete => request(ListActionKind::Delete),
            PendingItemEdit::MoveOnto(onto) => {
                let (from, to) = place.zip(self.section_place(onto))?;
                Some(SectionRequest::carrying(from, to as i64 - from as i64))
            }
        }
    }

    /// The first section that another song, chosen alike but for its form, does not have there: one added, copied, moved
    /// or deleted, named from the form that contains it, this song's for one moved.
    pub(super) fn changed_section(&self, other: &NewSong) -> Option<ChangedItem> {
        if !self.choices.differs_in_form_alone(&other.choices) {
            return None;
        }
        let (form, others) = (self.charts.form(), other.charts.form());
        let place = place_apart(form, others)?;
        let with_it = if form.len() < others.len() { other } else { self };
        let item = section_item(place.min(form.len().saturating_sub(1)));
        Some(ChangedItem { item, words: with_it.section_words(place)? })
    }
}
