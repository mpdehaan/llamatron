// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lists a page shows on a tab of its own, as the text UI's: a clip's Patterns and a track's, a scene's or a
//! clip's More Generators. Each works as every other list: ENTER or a double click on a row opens what it names, `Bksp`
//! takes it out of the list, and "+ Add" or A adds one, each change the model's operation and one step of the set's
//! history. A clip adds a pattern it chooses among those of its track's kind, or a new one it names; More Generators
//! adds one of the generators the set holds.

use llamatron_model::addresses::listed_generators::{LIST_GENERATOR, UNLIST_GENERATOR};
use llamatron_model::addresses::GeneratorOwner;
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::objects::song::clip_patterns::{ADD_TO_CLIP, REMOVE_CLIP_PATTERN};
use llamatron_model::objects::song::clipboard::ArrangePlace;
use llamatron_strings::text::labels::{MSG_PATTERNS_LABEL, MSG_USER_TAB};

use crate::description::page::UiPageDescription;
use crate::description::sidebar::UiModeId;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::page_address::UiPageAddress;
use crate::window::UiWindow;

/// The list a page's tab shows: a clip's patterns, by its cell, or what a track, a scene or a clip lists on its More
/// Generators tab.
enum UiPageList {
    Patterns(ArrangePlace),
    Generators(GeneratorOwner),
}

impl UiPageList {
    /// The operations of the list: what its Add runs, and what `Bksp` on a row runs.
    fn operations(&self) -> (&'static Operation, &'static Operation) {
        match self {
            UiPageList::Patterns(_) => (&ADD_TO_CLIP, &REMOVE_CLIP_PATTERN),
            UiPageList::Generators(_) => (&LIST_GENERATOR, &UNLIST_GENERATOR),
        }
    }

    /// What the list's operations act on: the clip's cell, or the holder of the generators.
    fn into_target(self, is_playing: bool) -> Target {
        match self {
            UiPageList::Patterns(place) => Target::Arranged { place, is_playing },
            UiPageList::Generators(holder) => Target::Generators(holder),
        }
    }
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
                UiPageList::Patterns(ArrangePlace::Cell { scene, track })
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
        let Some((list, _)) = self.page_list(None) else { return };
        let (add, _) = list.operations();
        let target = list.into_target(self.session.playback.transport().is_playing());
        self.run_operation(add, Request::new(target));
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
        let Some((list, Some(row))) = self.page_list(Some(place)) else { return };
        let (_, remove) = list.operations();
        let list = Box::new(list.into_target(self.session.playback.transport().is_playing()));
        self.run_operation(remove, Request::new(Target::Row { list, row }));
    }
}
