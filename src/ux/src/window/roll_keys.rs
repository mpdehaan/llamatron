// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll by keys, on a pattern's Roll tab, as the tracker's piano roll takes them: Space and ENTER put a note
//! of the entry size where the cursor is or take the note there away, `Bksp` takes it away, `[` and `]` shorten and
//! lengthen it by a step, X splits it at the cursor, the period steps it sharp or flat, the cursor following it, G
//! grabs it, E asks the entry size, H opens the Chord dialog on the note under the cursor and K the Keyswitch dialog.
//! Each change is one step of the set's history; a refusal is lit in the status.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::pattern::ENTRY_SIZE;
use llamatron_session::chord_dialog::ChordList;
use llamatron_session::document::whole_pattern::entry_sizes;
use llamatron_session::pattern_page::roll::Roll;
use llamatron_session::pattern_page::roll_edits::RollAct;
use llamatron_session::playback::realtime::preview::PatternToHear;
use llamatron_strings::text::errors::ERR_NO_NOTE_ON_STEP;
use llamatron_strings::text::labels::{MSG_ENTRY_SIZE_LABEL, MSG_SONG_ENTRY_SIZE_CHOICE};

use crate::keys::constants::{BACKSPACE, ENTER, SPACE};
use crate::looks::bespoke::pattern::{shown_pattern, UiPatternTab};
use crate::subwindows::chord::UiChordDialog;
use crate::subwindows::keyswitch::UiKeyswitchDialog;
use crate::subwindows::step_dialog::UiStepDialog;
use crate::window::picker::{UiPicker, UiPickerSubject};
use crate::window::questions::UiQuestion;
use crate::window::UiWindow;

/// The act a key makes on the piano roll where no action of the page takes it.
pub(crate) fn roll_act_of(key: &str) -> Option<RollAct> {
    match key {
        SPACE | ENTER => Some(RollAct::Place),
        BACKSPACE => Some(RollAct::Erase),
        _ => None,
    }
}

impl UiWindow {
    /// H on the Roll: the Chord dialog on the note under the cursor, a note of the entry size put there first, unheard,
    /// where there is none.
    pub(crate) fn pick_chord_on_roll(&mut self) {
        let Some(shown) = shown_pattern(&self.session.document, self.trail.top()) else { return };
        let target = shown.page(&self.session.document).roll_target();
        if target.covering.is_none() {
            let made = self.session.document.make_roll_edit(&shown.name, &target, RollAct::Place);
            self.finish_pattern_edit(made);
        }
        let roll = Roll::of(&self.session.document, &shown.name);
        if let Some(start) = roll.covering.get(&target.step).copied() {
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
        let Some(shown) = shown_pattern(&self.session.document, self.trail.top()) else { return };
        let Some(start) = shown.page(&self.session.document).roll_target().covering else {
            return self.refuse(ERR_NO_NOTE_ON_STEP.to_string());
        };
        let keyswitch = UiKeyswitchDialog::of(&self.session.document, &shown.name, start);
        self.open_step_dialog(UiStepDialog::Keyswitch(keyswitch));
    }

    /// An act of the piano roll where its cursor is, on the Roll tab, made as one undo step; Sharp or flat's cursor
    /// follows the note to its new pitch.
    pub(crate) fn act_on_roll(&mut self, act: RollAct) {
        let Some(shown) = shown_pattern(&self.session.document, self.trail.top()) else { return };
        if shown.tab != UiPatternTab::Roll {
            return;
        }
        let target = shown.page(&self.session.document).roll_target();
        let made = self.session.document.make_roll_edit(&shown.name, &target, act);
        if made.is_ok() && act == RollAct::SharpOrFlat {
            let roll = Roll::of(&self.session.document, &shown.name);
            let pitch = target.note_under_cursor.and_then(|start| roll.pitch_of(start));
            self.trail.top_mut().pattern.go_to_pitch(pitch);
        }
        let is_put = made.is_ok() && act == RollAct::Place && target.note_under_cursor.is_none();
        self.finish_pattern_edit(made);
        if is_put {
            self.hear_note(&shown.name, target.step);
        }
    }

    /// A note just put on the roll heard once, by the step it starts on (1008 A, 1546 A); one that cannot be heard,
    /// such as where no sound can play, says nothing, so that putting notes never stops for it.
    fn hear_note(&mut self, name: &str, start: usize) {
        let listened = PatternToHear { pattern: name.to_string(), opened_track: None };
        self.session.hear_note(&listened, start).ok();
    }

    /// E: the entry sizes in a picker, the song's first, on the pattern's own.
    pub(crate) fn ask_entry_size(&mut self) {
        let Some(shown) = shown_pattern(&self.session.document, self.trail.top()) else { return };
        let own = self
            .session
            .document
            .setlist()
            .pattern(&shown.name)
            .and_then(|pattern| pattern.own(&ENTRY_SIZE));
        let sizes = entry_sizes();
        let current =
            own.and_then(|own| sizes.iter().position(|size| *size == own)).map_or(0, |at| at + 1);
        let rows = std::iter::once(MSG_SONG_ENTRY_SIZE_CHOICE.to_string())
            .chain(sizes.iter().map(ToString::to_string))
            .map(|row| vec![row]);
        let subject = UiPickerSubject::Question(UiQuestion::EntrySize(shown.name));
        self.open_picker(UiPicker::asking(subject, MSG_ENTRY_SIZE_LABEL, rows.collect(), current));
    }

    /// The entry size chosen by its row: the song's, else one of the sizes.
    pub(crate) fn choose_entry_size(&mut self, name: &str, row: usize) {
        let size = row.checked_sub(1).and_then(|at| entry_sizes().get(at).copied());
        let set = self.session.document.set_entry_size(name, size);
        self.finish_pattern_edit(set);
    }
}
