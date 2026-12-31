// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person does with the row of a clip's patterns: choosing one, adding one, taking one out and renaming one, each
//! change the model's operation and one step of the set's history; and what Rename names on any other page.

use llamatron_model::addresses::listed_item::{ListedItem, RENAME};
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::song::clip_patterns::{ADD_TO_CLIP, REMOVE_CLIP_PATTERN};
use llamatron_model::objects::song::clipboard::ArrangePlace;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::page_address::PageAddress;

use crate::description::page::UiPageDescription;
use crate::description::pattern_row::UiPlacedPattern;
use crate::window::field_edit::UiFieldInput;
use crate::window::UiWindow;

impl UiWindow {
    /// The clip whose row of patterns the page shows, as its operations act on it; none on any other page or tab.
    fn clip_in_row(&self) -> Option<Target> {
        let &PageAddress::Clip { track, scene } = self.page_address() else { return None };
        let place = ArrangePlace::Cell { scene, track };
        let is_playing = self.session.playback.transport().is_playing();
        self.has_clip_patterns().then_some(Target::Arranged { place, is_playing })
    }

    /// Whether the page shows the row of a clip's patterns, which a pattern can be added to.
    pub(super) fn has_clip_patterns(&self) -> bool {
        let scope = self.session.document.scope();
        self.session.navigation.trail().top().clip_patterns(scope).is_some()
    }

    /// The index and the name of the pattern whose name a place of the row is; none for any other place.
    fn clip_pattern_at(&self, place: &Focus) -> Option<(usize, String)> {
        let page = self.describe_page();
        let (UiPageDescription::Details(details), Focus::Row(row)) = (&*page, place) else {
            return None;
        };
        let patterns = &details.pattern_row.as_ref()?.patterns;
        let is_it = |pattern: &UiPlacedPattern| pattern.row.as_ref() == Some(row);
        let index = patterns.iter().position(is_it)?;
        Some((index, patterns[index].name.clone()))
    }

    /// A clip asks where its new pattern comes from, the cursor on the button that adds it.
    pub(super) fn add_clip_pattern(&mut self) {
        let Some(clip) = self.clip_in_row() else { return };
        self.session.navigation.trail_mut().top_mut().cursor = Some(Focus::NewItem);
        self.run_operation(&ADD_TO_CLIP, Request::new(clip));
    }

    pub(super) fn choose_clip_pattern(&mut self, place: Focus) {
        let Some((index, _)) = self.clip_pattern_at(&place) else { return };
        let visit = self.session.navigation.trail_mut().top_mut();
        visit.choose_pattern(index);
        visit.cursor = Some(place);
    }

    /// The last pattern of a clip is refused.
    pub(super) fn remove_clip_pattern(&mut self, place: &Focus) {
        let (Some(clip), Some((row, _))) = (self.clip_in_row(), self.clip_pattern_at(place)) else {
            return;
        };
        let target = Target::Row { list: Box::new(clip), row };
        self.run_operation(&REMOVE_CLIP_PATTERN, Request::new(target));
    }

    /// What Rename names on a page with no Name field: a track or a scene on its page; and on a page that shows a
    /// pattern's notes the pattern whose name the cursor is on in the row of a clip's patterns, else the one whose notes
    /// are shown.
    pub(super) fn item_to_rename(&self) -> Option<ListedItem> {
        match *self.page_address() {
            PageAddress::Track { track } => return Some(ListedItem::Track(track)),
            PageAddress::Scene { scene } => return Some(ListedItem::Scene(scene)),
            _ => {}
        }
        let cursor = self.session.navigation.trail().top().cursor.as_ref();
        let under_cursor = cursor.and_then(|place| self.clip_pattern_at(place));
        let name = under_cursor.map(|(_, name)| name);
        let name = name.or_else(|| self.shown_pattern().map(|shown| shown.name))?;
        Some(ListedItem::Named { section: SetSectionWords::PATTERNS, name })
    }

    /// Asks the new name of what the page's Name field names, or of the item that a page of no such field names.
    pub(super) fn ask_new_name(&mut self) {
        match self.item_to_rename() {
            Some(item) if !self.has_name_field() => {
                self.run_operation(&RENAME, Request::new(self.session.listed_target(item)));
            }
            _ => self.edit_field(FieldId::Name, UiFieldInput::Prompt),
        }
    }
}
