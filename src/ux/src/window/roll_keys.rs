// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll by keys, on a pattern's Roll tab, as the tracker's piano roll takes them: Space and ENTER put a note
//! of the entry size where the cursor is or take the note there away, `Bksp` takes it away, `[` and `]` shorten and
//! lengthen it by a step, X splits it at the cursor, the period steps it sharp or flat, the cursor following it, G
//! grabs it, E asks the entry size, H opens the Chord dialog on the note under the cursor and K the Keyswitch dialog.
//! Each change is the model's operation, one step of the set's history; a refusal is shown as every refusal is.

use llamatron_core::editing::refused::Refused;
use llamatron_model::commands::operation::{Operation, Target};
use llamatron_model::constants::tabs;
use llamatron_model::objects::pattern::note_edits::{
    NotePlace, ERASE_NOTE, PLACE_NOTE, SHARP_OR_FLAT,
};
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::pattern::ASK_ENTRY_SIZE;
use llamatron_model::pages::chord_lists::ChordList;
use llamatron_playback::realtime::preview::PatternToHear;
use llamatron_session::input::key::Key;
use llamatron_strings::text::errors::ERR_NO_NOTE_ON_STEP;

use crate::subwindows::chord::UiChordDialog;
use crate::subwindows::keyswitch::UiKeyswitchDialog;
use crate::subwindows::step_dialog::UiStepDialog;
use crate::window::UiWindow;

impl UiWindow {
    /// A key on the piano roll where no action of the page takes it: Space and ENTER put a note or take it away, `Bksp`
    /// takes it away; false for any other key.
    pub(crate) fn press_on_roll(&mut self, key: Key) -> bool {
        match key {
            Key::Space | Key::Enter => self.place_note(),
            Key::Backspace => {
                self.act_on_roll(&ERASE_NOTE);
            }
            _ => return false,
        }
        true
    }

    /// H on the Roll: the Chord dialog on the note under the cursor, a note of the entry size put there first, unheard,
    /// where there is none.
    pub(crate) fn pick_chord_on_roll(&mut self) {
        let Some(shown) = self.shown_pattern() else { return };
        let place = shown.page(&self.session.document).note_place();
        if place.covering.is_none() {
            self.act_on_roll(&PLACE_NOTE);
        }
        let roll = Roll::of(self.session.document.scope(), &shown.name);
        if let Some(start) = roll.covering.get(&place.step).copied() {
            self.pick_chord(&shown.name, start, ChordList::Quality);
        }
    }

    /// The Chord dialog on a step of a pattern, its cursor on a list.
    pub(crate) fn pick_chord(&mut self, pattern: &str, step: usize, opens_on: ChordList) {
        if let Some(chord) = UiChordDialog::of(&self.session.document, pattern, step, opens_on) {
            self.open_step_dialog(UiStepDialog::Chord(Box::new(chord)));
        }
    }

    /// K on the Roll: the Keyswitch dialog on the note under the cursor; refused where there is none.
    pub(crate) fn pick_keyswitches_on_roll(&mut self) {
        let Some(shown) = self.shown_pattern() else { return };
        let Some(start) = shown.page(&self.session.document).note_place().covering else {
            return self.show_refusal(Refused::said(ERR_NO_NOTE_ON_STEP.to_string()));
        };
        let keyswitch = UiKeyswitchDialog::of(&self.session.document, &shown.name, start);
        self.open_step_dialog(UiStepDialog::Keyswitch(keyswitch));
    }

    /// An edit of the piano roll where its cursor is, on the Roll tab, run as the model's operation, one undo step; the
    /// place it changed the pattern at, none where it changed nothing or the Roll is not shown.
    pub(crate) fn act_on_roll(&mut self, operation: &'static Operation) -> Option<NotePlace> {
        let shown = self.shown_pattern().filter(|shown| shown.tab == tabs::ROLL)?;
        let place = shown.page(&self.session.document).note_place();
        self.run_on_cell(operation, Target::Note(place.clone())).then_some(place)
    }

    /// Space or ENTER: a note put where the cursor is and heard once, or the note there taken away.
    pub(crate) fn place_note(&mut self) {
        let put = self.act_on_roll(&PLACE_NOTE).filter(|place| place.note_under_cursor.is_none());
        if let Some(place) = put {
            self.hear_note(&place.name, place.step);
        }
    }

    /// Sharp or flat: the note under the cursor stepped sharp or flat, the cursor following it to its new pitch.
    pub(crate) fn step_sharp_or_flat(&mut self) {
        let Some(place) = self.act_on_roll(&SHARP_OR_FLAT) else { return };
        let roll = Roll::of(self.session.document.scope(), &place.name);
        let pitch = place.note_under_cursor.and_then(|start| roll.pitch_of(start));
        self.session.navigation.trail_mut().top_mut().pattern.go_to_pitch(pitch);
    }

    /// A note just put on the roll heard once, by the step it starts on (1008 A, 1546 A); one that cannot be heard,
    /// such as where no sound can play, says nothing, so that putting notes never stops for it.
    fn hear_note(&mut self, name: &str, start: usize) {
        let listened = PatternToHear { pattern: name.to_string(), opened_track: None };
        self.session.playback.hear_note(&self.session.document, &listened, start).ok();
    }

    /// E: the entry size asked as the pattern's Entry size field asks it.
    pub(crate) fn ask_entry_size(&mut self) {
        self.run_on_pattern(&ASK_ENTRY_SIZE);
    }
}
