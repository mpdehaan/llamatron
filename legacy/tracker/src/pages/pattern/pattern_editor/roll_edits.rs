// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Edits the notes on the piano roll, and picks a step's chord, keyswitches and entry size.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;
use llamatron_model::objects::pattern::ENTRY_SIZE;
use llamatron_session::chord_dialog::ChordList;
use llamatron_session::document::whole_pattern::entry_sizes;
use llamatron_session::pattern_page::roll::Roll;
use llamatron_session::pattern_page::roll_edits::RollAct;
use llamatron_strings::errors;

use super::PatternEditor;
use crate::dialogs::chord::{ChordDialog, ChordDialogOptions};
use crate::dialogs::keyswitch::KeyswitchDialog;
use crate::dialogs::{PickerDialog, PickerOption};
use crate::prelude::*;

impl PatternEditor {
    /// An act of the piano roll where its cursor is, made through the session; Sharp or flat's cursor follows the note
    /// to its new pitch.
    pub(super) fn roll_act(&mut self, app: &mut App, act: RollAct) {
        let target = self.page(app).roll_target();
        match app.session.document.make_roll_edit(&self.name, &target, act) {
            Err(refusal) => app.refuse(&refusal),
            Ok(()) if act == RollAct::SharpOrFlat => {
                let roll = Roll::of(&app.session.document, &self.name);
                let pitch = target.note_under_cursor.and_then(|start| roll.pitch_of(start));
                self.view.go_to_pitch(pitch);
            }
            Ok(()) => {}
        }
    }

    pub(super) fn pick_chord_at_cursor(&mut self, app: &mut App) {
        let target = self.page(app).roll_target();
        if target.covering.is_none() {
            self.roll_act(app, RollAct::Place);
        }
        let roll = Roll::of(&app.session.document, &self.name);
        if let Some(start) = roll.covering.get(&target.step).copied() {
            self.pick_chord(app, start, ChordList::Quality);
        }
    }

    pub(super) fn pick_keyswitches_at_cursor(&self, app: &mut App) {
        let Some(start) = self.page(app).roll_target().covering else {
            app.refuse(errors::ERR_NO_NOTE_ON_STEP);
            return;
        };
        self.pick_keyswitches(app, start);
    }

    /// The Chord dialog on a step, its cursor on a list; the step follows the choice as it changes.
    pub(super) fn pick_chord(&self, app: &mut App, step: usize, opens_on: ChordList) {
        let Some(picker) = app.session.document.step_chord_dialog(&self.name, step, opens_on)
        else {
            return;
        };
        let name = self.name.clone();
        let describe = move |app: &App, choice: &_| {
            app.session.document.step_chord_words(&name, step, choice).sentences()
        };
        let name = self.name.clone();
        let keyboard = move |app: &App, choice: &_| {
            app.session.document.step_chord_keyboard(&name, step, choice)
        };
        let name = self.name.clone();
        let written = move |app: &mut App, choice: &_| {
            if let Err(refusal) = app.session.document.write_step_chord(&name, step, choice) {
                app.refuse(&refusal);
            }
        };
        let options = ChordDialogOptions {
            picker,
            describe: Box::new(describe),
            keyboard: Some(Box::new(keyboard)),
            on_change: Some(Box::new(written.clone())),
            on_choose: Box::new(written),
        };
        app.show_dialog(Box::new(ChordDialog::new(options)));
    }

    fn pick_keyswitches(&self, app: &mut App, step: usize) {
        let opened_track = self.opened_track.as_deref();
        let picker = app.session.document.step_keyswitch_dialog(&self.name, opened_track, step);
        let name = self.name.clone();
        let then = Box::new(move |app: &mut App, slots: Vec<usize>| {
            if let Err(refusal) = app.session.document.write_step_keyswitches(&name, step, slots) {
                app.refuse(&refusal);
            }
        });
        app.show_dialog(Box::new(KeyswitchDialog::new(picker, then)));
    }

    pub(super) fn pick_entry_size(&self, app: &mut App) {
        let pattern = app.session.document.setlist().pattern(&self.name);
        let written = pattern.and_then(|pattern| pattern.own(&ENTRY_SIZE));
        let sizes = entry_sizes();
        let mut picks = vec![PickerOption::of(labels::MSG_SONG_ENTRY_SIZE_CHOICE, None)];
        picks.extend(sizes.iter().map(|size| PickerOption::of(&size.to_string(), Some(*size))));
        let current = written
            .and_then(|written| sizes.iter().position(|size| *size == written))
            .map_or(0, |index| index + 1);
        let name = self.name.clone();
        let dialog = PickerDialog::running(
            labels::MSG_ENTRY_SIZE_LABEL,
            picks,
            current,
            move |app: &mut App, size: &Option<Rational>| {
                if let Err(refusal) = app.session.document.set_entry_size(&name, *size) {
                    app.refuse(&refusal);
                }
            },
        );
        app.show_dialog(Box::new(dialog));
    }
}
