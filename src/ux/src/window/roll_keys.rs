// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll's commands (what a key does on the
//! roll's cell is the session's): a note put of the entry size where the cursor is, `[` and `]` shorten and lengthen
//! it by a step, X splits it at the cursor, and S and F make it sharp or flat, the cursor following it. Each change
//! is the model's operation, one step of the set's history, all of a note's `[` and `]` until the cursor leaves it one
//! step, a note whose pitch it wrote heard as its outcome says; a refusal is shown as every refusal is.

use llamatron_model::commands::operation::{Operation, Target};
use llamatron_model::objects::pattern::note_edits::{NotePlace, PLACE_NOTE};
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_session::navigation::open_pages::PageVisit;

use crate::window::UiWindow;

impl UiWindow {
    /// The pattern shown as its piano roll draws it; none on a page that shows no pattern's notes.
    pub(crate) fn shown_roll(&self) -> Option<Roll<'_>> {
        self.roll_on(self.session.navigation.trail().top())
    }

    /// The pattern that a page shows as its piano roll draws it; none where the page shows no pattern's notes.
    pub(super) fn roll_on<'a>(&'a self, visit: &'a PageVisit) -> Option<Roll<'a>> {
        let scope = self.session.document.scope();
        let name = visit.shown_pattern(scope);
        let name = name.filter(|name| scope.setlist().pattern(name).is_some())?;
        Some(Roll::of(scope, &name).over(visit.pattern.behind().backdrop()))
    }

    /// An edit of the piano roll where its cursor is, run as the model's operation, one undo step; the place it changed the
    /// pattern at, none where it changed nothing or no piano roll is shown.
    pub(crate) fn act_on_roll(&mut self, operation: &'static Operation) -> Option<NotePlace> {
        let shown = self.shown_pattern().filter(|shown| !shown.is_kit)?;
        let place = shown.page(&self.session.document).note_place();
        self.run_on_cell(operation, Target::Note(place.clone())).then_some(place)
    }

    /// Space or ENTER: a note put where the cursor is, or the note there taken away.
    pub(crate) fn place_note(&mut self) {
        self.act_on_roll(&PLACE_NOTE);
    }

    /// Makes the note under the cursor sharp, flat or natural, the cursor following it to its new pitch.
    pub(crate) fn toggle_accidental(&mut self, toggle: &'static Operation) {
        let Some(place) = self.act_on_roll(toggle) else { return };
        let roll = Roll::of(self.session.document.scope(), &place.name);
        let pitch = place.note_under_cursor.and_then(|start| roll.pitch_of(start));
        self.session.navigation.trail_mut().top_mut().pattern.go_to_pitch(pitch);
    }
}
