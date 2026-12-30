// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll's commands, on a pattern's Roll tab (what a key does on the
//! roll's cell is the session's): a note put of the entry size where the cursor is, `[` and `]` shorten and lengthen
//! it by a step, X splits it at the cursor, and the period steps it sharp or flat, the cursor following it. Each change
//! is the model's operation, one step of the set's history, all of a note's `[` and `]` until the cursor leaves it one
//! step, a note whose pitch it wrote heard as its outcome says; a refusal is shown as every refusal is.

use llamatron_model::commands::operation::{Operation, Target};
use llamatron_model::constants::tabs;
use llamatron_model::objects::pattern::note_edits::{NotePlace, PLACE_NOTE, SHARP_OR_FLAT};
use llamatron_model::objects::pattern::roll::Roll;

use crate::window::UiWindow;

impl UiWindow {
    /// The pattern shown as its piano roll draws it; none off a pattern's page.
    pub(crate) fn shown_roll(&self) -> Option<Roll<'_>> {
        let visit = self.session.navigation.trail().top();
        let scope = self.session.document.scope();
        let name =
            visit.address.pattern_name().filter(|name| scope.setlist().pattern(name).is_some());
        Some(Roll::of(scope, name?).over(visit.pattern.behind().backdrop()))
    }

    /// An edit of the piano roll where its cursor is, on the Roll tab, run as the model's operation, one undo step; the
    /// place it changed the pattern at, none where it changed nothing or the Roll is not shown.
    pub(crate) fn act_on_roll(&mut self, operation: &'static Operation) -> Option<NotePlace> {
        let shown = self.shown_pattern().filter(|shown| shown.tab == tabs::ROLL)?;
        let place = shown.page(&self.session.document).note_place();
        self.run_on_cell(operation, Target::Note(place.clone())).then_some(place)
    }

    /// Space or ENTER: a note put where the cursor is, or the note there taken away.
    pub(crate) fn place_note(&mut self) {
        self.act_on_roll(&PLACE_NOTE);
    }

    /// Sharp or flat: the note under the cursor stepped sharp or flat, the cursor following it to its new pitch.
    pub(crate) fn step_sharp_or_flat(&mut self) {
        let Some(place) = self.act_on_roll(&SHARP_OR_FLAT) else { return };
        let roll = Roll::of(self.session.document.scope(), &place.name);
        let pitch = place.note_under_cursor.and_then(|start| roll.pitch_of(start));
        self.session.navigation.trail_mut().top_mut().pattern.go_to_pitch(pitch);
    }
}
