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
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::objects::generators::registry::listed_generator;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::song::clip_patterns::{remove_clip_pattern, ADD_TO_CLIP};
use llamatron_model::objects::song::clipboard::ArrangePlace;
use llamatron_strings::text::errors::ERR_MAKE_A_GENERATOR_FIRST;
use llamatron_strings::text::labels::{MSG_PATTERNS_LABEL, MSG_USER_TAB};
use llamatron_strings::text::messages::MSG_ADD_GENERATOR_TITLE;

use crate::description::page::UiPageDescription;
use crate::description::sidebar::UiModeId;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::page_address::UiPageAddress;
use crate::window::picker::{UiPicker, UiPickerFrame, UiPickerSubject};
use crate::window::UiWindow;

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
            Some((UiPageList::Patterns { .. }, _)) => {
                let &UiPageAddress::Clip { track, scene } = self.page_address() else { return };
                let place = ArrangePlace::Cell { scene, track };
                let is_playing = self.session.transport.is_playing();
                self.run_operation(
                    &ADD_TO_CLIP,
                    Request::new(Target::Arranged { place, is_playing }),
                );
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
                document.change_set_in(|edited| remove_clip_pattern(edited, scene, track, at))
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
