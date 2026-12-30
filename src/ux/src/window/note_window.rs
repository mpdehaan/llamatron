// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window of the note under a pattern's cursor opened, a note put there first where the step is blank.

use llamatron_model::addresses::note_ref::NoteRef;
use llamatron_model::commands::operation::Target;
use llamatron_model::objects::pattern::hit_edits::PUT_HIT;
use llamatron_model::objects::pattern::note_edits::PLACE_NOTE;
use llamatron_session::navigation::page_address::PageAddress;

use crate::window::UiWindow;

impl UiWindow {
    /// Edit note: the window of the note or of the kit's hit under the cursor opened, one put there first where there is
    /// none, which stays as the window closes; nothing where none can be put there.
    pub(crate) fn edit_note(&mut self) {
        let address = self.note_address().or_else(|| {
            self.put_note();
            self.note_address()
        });
        if let Some(address) = address {
            self.open_with_keys(address);
        }
    }

    /// The page of the note or of the hit under the cursor of the pattern shown; none where there is none.
    fn note_address(&self) -> Option<PageAddress> {
        let shown = self.shown_pattern()?;
        let document = &self.session.document;
        let kind = document.setlist().pattern_type(&shown.name)?;
        let position = shown.page(document).note_position()?;
        let opened_track = shown.opened_clip.map(|clip| clip.track);
        let (pattern, opened_clip) = (shown.name, shown.opened_clip);
        let note = NoteRef { pattern, position, opened_clip, opened_track };
        Some(PageAddress::Note { note, kind })
    }

    /// Put a note where the piano roll's cursor is, or a hit where the kit's is.
    fn put_note(&mut self) {
        let Some(shown) = self.shown_pattern() else { return };
        let page = shown.page(&self.session.document);
        if page.is_kit() {
            let hit = Target::Hit(page.kit_place());
            self.run_on_cell(&PUT_HIT, hit);
            self.note_put_voice();
        } else {
            self.act_on_roll(&PLACE_NOTE);
        }
    }
}
