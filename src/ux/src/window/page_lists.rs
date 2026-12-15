// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lists a page shows on a tab of its own, as the text UI's: a clip's Patterns and a track's, a scene's or a
//! clip's More Generators. Each works as every other list: ENTER or a double click on a row opens what it names, `Bksp`
//! takes it out of the list, and "+ Add" or A adds one, each change one step of the set's history. A clip adds a
//! pattern it chooses among those of its track's kind, or a new one it names; More Generators adds one of the
//! generators the set holds.

use llamatron_core::editing::refused::Refused;
use llamatron_model::addresses::GeneratorOwner;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::generators::registry::listed_generator;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::naming::name_order;
use llamatron_session::document::clip_slots::ArrangeCell;
use llamatron_session::document::clips::NewClipPattern;
use llamatron_strings::text::errors::ERR_MAKE_A_GENERATOR_FIRST;
use llamatron_strings::text::labels::{
    MSG_ADD_PATTERN_CHOICES, MSG_ADD_PATTERN_TITLE, MSG_PATTERNS_LABEL, MSG_USER_TAB,
};
use llamatron_strings::text::messages::{MSG_ADD_GENERATOR_TITLE, MSG_NEW_PATTERN_PROMPT};

use crate::description::page::UiPageDescription;
use crate::description::sidebar::UiModeId;
use crate::subwindows::confirmation::UiConfirmation;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::page_address::UiPageAddress;
use crate::window::picker::{UiPicker, UiPickerFrame, UiPickerSubject};
use crate::window::questions::UiQuestion;
use crate::window::UiWindow;

/// The pattern a clip's list adds: one the set holds, or a new one, by its name.
#[derive(Clone, Copy)]
pub enum UiAddedPattern<'a> {
    Existing(&'a str),
    New(&'a str),
}

/// The list a page's tab shows: a clip's patterns, by its scene's place and its track, or what a track, a scene or a
/// clip lists on its More Generators tab.
enum UiPageList {
    Patterns { scene: usize, track: TrackId },
    Generators(GeneratorOwner),
}

impl UiWindow {
    /// The list the page's tab shows, and the place of a row of it among the items it lists, counted from 0; none on
    /// a tab of no such list.
    fn page_list(&self, place: Option<&UiCursorPlace>) -> Option<(UiPageList, Option<usize>)> {
        let page = self.describe_page();
        let UiPageDescription::Details(details) = &*page else { return None };
        let tab = details.chosen_tab()?.title.clone();
        let rows = details.list.iter().flat_map(|list| &list.rows).filter(|row| !row.is_new_item);
        let at = match place {
            Some(UiCursorPlace::Row(name)) => rows.clone().position(|row| row.name() == name),
            _ => None,
        };
        let list = match self.page_address() {
            &UiPageAddress::Clip { track, scene } if tab == MSG_PATTERNS_LABEL => {
                UiPageList::Patterns { scene: self.scene_index(scene)?, track }
            }
            address if tab == MSG_USER_TAB => {
                UiPageList::Generators(address.generator_owner(self.session.document.song())?)
            }
            _ => return None,
        };
        Some((list, at))
    }

    /// The row that adds to the page's list, pressed, or A: a clip asks where its new pattern comes from; More
    /// Generators offers the generators its holder may list, refused in the status where the set has none.
    pub(crate) fn add_on_page(&mut self) {
        match self.page_list(None) {
            Some((UiPageList::Patterns { scene, track }, _)) => {
                let rows = MSG_ADD_PATTERN_CHOICES.iter().map(|row| (*row).to_string()).collect();
                let question = UiQuestion::PatternSource { scene, track };
                self.ask_choice(question, MSG_ADD_PATTERN_TITLE, rows);
            }
            Some((UiPageList::Generators(holder), _)) => {
                let document = &self.session.document;
                let offered = holder.offered(document.scope());
                if offered.is_empty() {
                    return self
                        .show_refusal(Refused::said(ERR_MAKE_A_GENERATOR_FIRST.to_string()));
                }
                let setlist = document.setlist();
                let shown = offered.iter().map(|name| listed_generator(setlist, name)).collect();
                let subject = UiPickerSubject::ListedGenerator(holder, offered);
                let frame = UiPickerFrame::dialog(MSG_ADD_GENERATOR_TITLE);
                self.open_picker(UiPicker::of_names(subject, frame, shown, None));
            }
            None => {}
        }
    }

    /// Ask the pattern a clip adds: one of its track's kind, by name, or a new one it names, as the text UI's choice
    /// asks.
    pub(crate) fn ask_added_pattern(&mut self, scene: usize, track: TrackId, row: usize) {
        let document = &self.session.document;
        if row == 0 {
            let mut names = document.patterns_for_track(track);
            names.sort_by_key(|name| name_order(name));
            let question = UiQuestion::ExistingPattern { scene, track, names: names.clone() };
            return self.ask_choice(question, MSG_ADD_PATTERN_TITLE, names);
        }
        let word = document.song().track_own_name(track);
        let suggested = document.setlist().new_name(SetSectionWords::PATTERNS, &word);
        let question = UiQuestion::NewClipPattern { scene, track };
        let asked = UiConfirmation::of_question(question, MSG_NEW_PATTERN_PROMPT, Vec::new());
        self.confirm(asked.with_text(suggested));
    }

    /// A pattern of the set added to a clip's list, or a new one by a name, the cursor on its row.
    pub(crate) fn add_clip_pattern(&mut self, cell: ArrangeCell, added: UiAddedPattern<'_>) {
        let document = &mut self.session.document;
        let (scene, track) = (cell.scene, cell.track);
        let (name, added) = match added {
            UiAddedPattern::New(name) => {
                let new = NewClipPattern { name, steps: document.new_pattern_steps() };
                (name, document.add_new_clip_pattern(scene, track, &new))
            }
            UiAddedPattern::Existing(name) => (name, document.add_clip_pattern(scene, track, name)),
        };
        match added {
            Ok(()) => self.finish_edit(Some(UiCursorPlace::Row(name.to_string()))),
            Err(refusal) => self.show_refusal(refusal),
        }
    }

    /// List a generator after those a track, a scene or a clip lists, one step of the history, the cursor
    /// on its row; refused in the status where the holder refuses it.
    pub(crate) fn list_generator(&mut self, holder: &GeneratorOwner, name: &str) {
        let document = &mut self.session.document;
        match document.change_set_in(|edited| holder.list_generator(edited, name)) {
            Ok(()) => {
                let row = listed_generator(self.session.document.setlist(), name);
                self.finish_edit(Some(UiCursorPlace::Row(row)));
            }
            Err(refused) => self.show_refusal(refused),
        }
    }

    /// ENTER or a double click on a row of More Generators: the generator's page opens, the keys on it.
    pub(crate) fn open_listed(&mut self, place: &UiCursorPlace) {
        let Some((UiPageList::Generators(holder), Some(at))) = self.page_list(Some(place)) else {
            return;
        };
        if let Some(name) = holder.listed(self.session.document.scope()).get(at).cloned() {
            self.open_with_keys(UiPageAddress::Item { mode: UiModeId::Generators, name });
        }
    }

    /// `Bksp` on a row of the page's list: what it names taken out of the list, a clip's last pattern refused.
    pub(crate) fn remove_listed(&mut self, place: &UiCursorPlace) {
        let list = self.page_list(Some(place));
        let document = &mut self.session.document;
        let removed = match list {
            Some((UiPageList::Patterns { scene, track }, Some(at))) => {
                document.remove_clip_pattern(scene, track, at)
            }
            Some((UiPageList::Generators(holder), Some(at))) => {
                let unlisted = document.change_set_in(|edited| holder.unlist_generator(edited, at));
                unlisted
            }
            _ => return,
        };
        match removed {
            Ok(()) => self.finish_edit(None),
            Err(refusal) => self.show_refusal(refusal),
        }
    }
}
