// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chord window opened on the note under a piano roll's cursor, a note put there first where the step is blank; and
//! a click on its lists.

use llamatron_model::addresses::chord_ref::ChordRef;
use llamatron_model::objects::pattern::note_edits::PLACE_NOTE;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;

use crate::looks::chord::chord_row_at;
use crate::window::input::{UiClickCount, UiPointerButton, UiPointerPress};
use crate::window::UiWindow;

impl UiWindow {
    /// Chord: the window of the chord under the cursor opened, a note put there first where there is none, which stays as
    /// the window closes; nothing where none can be put there.
    pub(crate) fn open_chord(&mut self) {
        let chord = self.chord_under_cursor().or_else(|| {
            self.act_on_roll(&PLACE_NOTE);
            self.chord_under_cursor()
        });
        if let Some(chord) = chord {
            self.open_with_keys(PageAddress::Chord(chord));
        }
    }

    /// The chord under the cursor of the piano roll shown, or the one that sounds at its step; none where there is none.
    fn chord_under_cursor(&self) -> Option<ChordRef> {
        let shown = self.shown_pattern()?;
        let step = shown.page(&self.session.document).note_place().covering?;
        Some(ChordRef { pattern: shown.name, step })
    }

    /// A press of the pointer on the Chord window's lists: with the main button, what a click on the row there does, the
    /// second click of two doing nothing more; false for a press anywhere else.
    pub(crate) fn click_on_chord(&mut self, press: &UiPointerPress) -> bool {
        let Some(page) = self.session.chord_page() else { return false };
        if self.page_place(press.target) != Some(Focus::GridCell) {
            return false;
        }
        let is_click =
            press.button == UiPointerButton::Main && press.clicks == UiClickCount::Single;
        let row = press.cell.filter(|_| is_click).and_then(|cell| chord_row_at(&page, cell));
        if let Some(row) = row {
            self.session.click_on_chord(row);
        }
        true
    }
}
