// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The list a page shows on a tab: a clip's patterns, the first column of its Settings. It works as every other list:
//! ENTER or a double click on a row opens the pattern it names, `Bksp` takes it out of the clip, and "+ Add" or Ctrl+N
//! adds one, chosen among those of the clip's track's kind, or a new one that is named, each change the model's
//! operation and one step of the set's history.

use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::objects::song::clip_patterns::{ADD_TO_CLIP, REMOVE_CLIP_PATTERN};
use llamatron_model::objects::song::clipboard::ArrangePlace;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;

use crate::description::list::UiListRow;
use crate::description::page::UiPageDescription;
use crate::window::UiWindow;

impl UiWindow {
    /// The clip whose list of patterns the page's tab shows, by its cell, as its operations act on it; none on a tab of
    /// no list.
    fn page_list(&self) -> Option<Target> {
        let is_shown =
            self.session.navigation.trail().top().shows_list(self.session.document.scope());
        let &PageAddress::Clip { track, scene } = self.page_address() else { return None };
        let place = ArrangePlace::Cell { scene, track };
        let is_playing = self.session.playback.transport().is_playing();
        is_shown.then_some(Target::Arranged { place, is_playing })
    }

    /// The place of a row among the items the page's list has, counted from 0; none for a place that is no such row.
    fn page_list_index(&self, place: &Focus) -> Option<usize> {
        let page = self.describe_page();
        let (UiPageDescription::Details(details), Focus::Row(row)) = (&*page, place) else {
            return None;
        };
        let rows = details.list()?.rows.iter().filter(|row| row.is_item());
        row.index(rows.map(UiListRow::name))
    }

    /// Whether the page's tab shows a list that an item can be added to now, by the row that adds to it.
    pub(super) fn can_add_to_page_list(&self) -> bool {
        let (_, page) = self.laid_out_page();
        let UiPageDescription::Details(details) = &*page else { return false };
        details.has_adding_row()
    }

    /// The row that adds to the page's list, pressed, or Ctrl+N, the cursor going to that row: a clip asks where its new
    /// pattern comes from.
    pub(crate) fn add_on_page(&mut self) {
        let Some(clip) = self.page_list() else { return };
        self.session.navigation.trail_mut().top_mut().cursor = Some(Focus::NewItem);
        self.run_operation(&ADD_TO_CLIP, Request::new(clip));
    }

    /// ENTER or a double click on a row of the page's list: the pattern's page opens over the clip's.
    pub(crate) fn open_listed(&mut self, place: &Focus) {
        if let (Some(_), Focus::Row(row)) = (self.page_list_index(place), place) {
            self.open(PageAddress::pattern(row.name()));
        }
    }

    /// `Bksp` on a row of the page's list: the pattern it names taken out of the clip, its last pattern refused.
    pub(crate) fn remove_listed(&mut self, place: &Focus) {
        let (Some(clip), Some(row)) = (self.page_list(), self.page_list_index(place)) else {
            return;
        };
        let target = Target::Row { list: Box::new(clip), row };
        self.run_operation(&REMOVE_CLIP_PATTERN, Request::new(target));
    }
}
