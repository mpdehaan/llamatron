// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Save and Save As in the window, as the session's saving decides them and the text UI asks: Save writes the set to
//! its file, first asking where it has none, saving a copy where its file is protected, and before writing over a
//! file changed elsewhere; Save As asks where through the system's chooser, which itself asks before replacing a
//! file, and saves a copy there. What a save says stands in the status; why one could not, in a dialog on the glass.

use llamatron_session::saving::{protected_copy, typed_set_path, SaveDialog, SaveStep};

use crate::description::status::UiStatus;
use crate::subwindows::confirmation::UiConfirmation;
use crate::window::engine_request::{UiEngineRequest, UiFileChoice};
use crate::window::questions::UiQuestion;
use crate::window::UiWindow;

impl UiWindow {
    /// Save the set as the session's next step for it says.
    pub(crate) fn save(&mut self) {
        match self.session.save_step() {
            SaveStep::Refused(why) => self.refuse(why),
            SaveStep::SaveAs => self.choose_file(UiFileChoice::SaveAs),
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
        self.choosing = Some(choice);
        self.asked.push(UiEngineRequest::ChooseFile(choice));
    }

    /// A file chosen in the system's chooser: a copy of the set saved there where Save As asked, else the file opened;
    /// nothing where the chooser was closed with none.
    pub(crate) fn take_chosen(&mut self, path: Option<String>) {
        match (self.choosing.take(), path) {
            (Some(UiFileChoice::SaveAs), Some(path)) => self.save_copy_to(&path),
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
