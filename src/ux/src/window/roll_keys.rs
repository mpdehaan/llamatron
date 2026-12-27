// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll's commands, on a pattern's Roll tab (what a key does on the
//! roll's cell is the session's): a note put of the entry size where the cursor is, `[` and `]` shorten and lengthen
//! it by a step, X splits it at the cursor, the period steps it sharp or flat, the cursor following it, G grabs it, E
//! asks the entry size, H opens the Chord dialog on the note under the cursor and K the Keyswitch dialog. Each change
//! is the model's operation, one step of the set's history, all of a note's `[` and `]` until the cursor leaves it one
//! step, a note whose pitch it wrote heard as its outcome says; a refusal is shown as every refusal is.

use llamatron_core::editing::refused::Refused;
use llamatron_model::commands::operation::{Operation, Target};
use llamatron_model::constants::tabs;
use llamatron_model::objects::pattern::note_edits::{NotePlace, PLACE_NOTE, SHARP_OR_FLAT};
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::pattern::ASK_ENTRY_SIZE;
use llamatron_model::pages::chord_lists::ChordList;
use llamatron_session::chord_dialog::home::ChordHome;
use llamatron_strings::text::errors::ERR_NO_NOTE_ON_STEP;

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

    /// H on the Roll: the Chord dialog on the note under the cursor, a note of the entry size put there first where
    /// there is none.
    pub(crate) fn pick_chord_on_roll(&mut self) {
        let Some(shown) = self.shown_pattern() else { return };
        let covering =
            |window: &UiWindow| shown.page(&window.session.document).note_place().covering;
        if covering(self).is_none() {
            self.act_on_roll(&PLACE_NOTE);
        }
        if let Some(start) = covering(self) {
            let home = ChordHome::Step { pattern: shown.name.clone(), step: start };
            self.session.pick_chord(home, ChordList::Quality);
        }
    }

    /// K on the Roll: the Keyswitch dialog on the note under the cursor; refused where there is none.
    pub(crate) fn pick_keyswitches_on_roll(&mut self) {
        let Some(shown) = self.shown_pattern() else { return };
        let Some(start) = shown.page(&self.session.document).note_place().covering else {
            return self.session.show_refusal(Refused::said(ERR_NO_NOTE_ON_STEP.to_string()));
        };
        self.session.pick_keyswitches(&shown.name, start);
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

    /// E: the entry size asked as the pattern's Entry size field asks it.
    pub(crate) fn ask_entry_size(&mut self) {
        self.run_on_pattern(&ASK_ENTRY_SIZE);
    }
}
