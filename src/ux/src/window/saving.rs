// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Save and Save As in the window, as the session's saving decides them and the text UI asks: Save writes the set to
//! its file, first asking where it has none, saving a copy where its file is protected, and before writing over a
//! file changed elsewhere; Save As asks where through the system's chooser, which itself asks before replacing a
//! file, and saves a copy there. What a save says stands in the status; why one could not, in a dialog on the glass.
//! Quit, and the window's close button, ask first where the set has unsaved changes.

use llamatron_session::saving::{
    protected_copy, save_as_offer, typed_set_path, SaveDialog, SaveStep,
};
use llamatron_strings::text::labels::MSG_QUIT_BUTTONS;
use llamatron_strings::text::messages::MSG_QUIT_WITHOUT_SAVING_TITLE;

use crate::description::status::UiStatus;
use crate::subwindows::confirmation::UiConfirmation;
use crate::window::engine_request::{UiEngineRequest, UiFileChoice};
use crate::window::questions::UiQuestion;
use crate::window::UiWindow;

/// Quit's answers, of the text UI's buttons, before its Cancel, which the picker has of its own; the first quits without
/// saving.
const QUIT_ANSWERS: usize = 2;
const QUIT_WITHOUT_SAVING: usize = 0;

impl UiWindow {
    /// Quit, asking first where the set has unsaved changes, as the text UI asks: quit without saving, or save and then
    /// quit; the picker's Cancel keeps the window.
    pub(crate) fn quit(&mut self) {
        if !self.session.document.is_dirty() {
            self.asked.push(UiEngineRequest::Quit);
            return;
        }
        let answers = MSG_QUIT_BUTTONS[..QUIT_ANSWERS].iter().map(|answer| answer.to_string());
        self.ask_choice(UiQuestion::Quit, MSG_QUIT_WITHOUT_SAVING_TITLE, answers.collect());
    }

    /// Quit as answered: at once without saving, or once the set is saved, which Save then does.
    pub(crate) fn answer_quit(&mut self, row: usize) {
        if row == QUIT_WITHOUT_SAVING {
            self.asked.push(UiEngineRequest::Quit);
        } else {
            self.is_quitting = true;
            self.save();
        }
    }

    /// After an input, while the window quits once the set is saved: quit where it is saved; give quitting up where
    /// saving stopped short, with no question or chooser left open to answer.
    pub(crate) fn go_on_quitting(&mut self) {
        if !self.is_quitting {
            return;
        }
        if !self.session.document.is_dirty() {
            self.is_quitting = false;
            self.asked.push(UiEngineRequest::Quit);
        } else if !self.has_subwindow() && self.choosing.is_none() {
            self.is_quitting = false;
        }
    }

    /// Save the set as the session's next step for it says.
    pub(crate) fn save(&mut self) {
        match self.session.save_step() {
            SaveStep::Refused(why) => self.refuse(why),
            SaveStep::SaveAs => self.ask_save_as(),
            SaveStep::AskCopy(question) => self.ask_before_saving(UiQuestion::SaveCopy, question),
            SaveStep::Unchanged(said) => self.notice = UiStatus::new(said),
            SaveStep::AskOverwrite(question) => {
                self.ask_before_saving(UiQuestion::Overwrite, question);
            }
            SaveStep::Write => self.write_in_place(),
        }
    }

    /// Ask the system's chooser for a file, its answer coming back as the file chosen, for what it was asked.
    pub(crate) fn choose_file(&mut self, choice: UiFileChoice) {
        self.choosing = Some(choice.clone());
        self.asked.push(UiEngineRequest::ChooseFile(choice));
    }

    /// Ask the system's chooser where to save the set, offering its own file, else an untitled set file, as the text
    /// UI does.
    pub(crate) fn ask_save_as(&mut self) {
        let offer = save_as_offer(self.session.document.path());
        self.choose_file(UiFileChoice::SaveAs { offer });
    }

    /// A file chosen in the system's chooser: a copy of the set saved there where Save As asked, else the file opened;
    /// nothing where the chooser was closed with none.
    pub(crate) fn take_chosen(&mut self, path: Option<String>) {
        match (self.choosing.take(), path) {
            (Some(UiFileChoice::SaveAs { .. }), Some(path)) => self.save_copy_to(&path),
            (_, Some(path)) => self.open_set_file(path),
            (_, None) => {}
        }
    }

    /// Write the set to its own file.
    pub(crate) fn write_in_place(&mut self) {
        let written = self.session.save_in_place();
        self.tell_saved(written);
    }

    /// Save a copy of the set at a path, given the set's suffix where it has none; refused in a dialog for the set's
    /// own protected file.
    fn save_copy_to(&mut self, typed: &str) {
        let Some(path) = typed_set_path(typed) else {
            return;
        };
        if let Some(refusal) = protected_copy(&self.session, &path) {
            self.tell_in_dialog(&refusal);
            return;
        }
        let written = self.session.save_copy(&path);
        self.tell_saved(written);
    }

    /// Ask a question before saving, YES going on as the question says.
    fn ask_before_saving(&mut self, question: UiQuestion, dialog: SaveDialog) {
        self.confirm(UiConfirmation::of_question(question, dialog.title, dialog.lines));
    }

    /// Say what a save said in the status, or why it could not in a dialog.
    fn tell_saved(&mut self, written: Result<String, SaveDialog>) {
        match written {
            Ok(said) => self.notice = UiStatus::new(said),
            Err(failure) => self.tell_in_dialog(&failure),
        }
    }

    /// A dialog on the glass that only tells, which ESC closes.
    fn tell_in_dialog(&mut self, dialog: &SaveDialog) {
        self.open_subwindow(UiConfirmation::refusal(dialog.title, &dialog.lines));
    }
}
