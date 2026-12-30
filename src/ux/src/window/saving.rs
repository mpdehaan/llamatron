// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Save and Quit in the window, run as the model's operations on the set's file, and a file dropped on it: what a save
//! or an export says is shown in the status; why one could not, in a dialog on the glass.

use std::path::Path;

use llamatron_core::editing::refused::Refused;
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::file::set_file::{QUIT, SAVE};

use crate::window::UiWindow;

impl UiWindow {
    /// Quit, asking first where the set has unsaved changes: save and then quit, or quit without saving; Cancel leaves
    /// the window as it was.
    pub(crate) fn quit(&mut self) {
        self.run_on_set_file(&QUIT);
    }

    /// Run an operation on the set's file, such as Save or Quit, a scale previewed taken back first.
    pub(crate) fn run_on_set_file(&mut self, operation: &'static Operation) {
        self.session.end_gesture();
        self.run_operation(operation, Request::new(Target::File(self.session.document.set_file())));
    }

    /// Save the set, asking first as its file stands.
    pub(crate) fn save(&mut self) {
        self.run_on_set_file(&SAVE);
    }

    /// A file dropped on the window.
    pub(crate) fn take_dropped(&mut self, path: String) {
        if let Some(set_file) = self.session.take_dropped(path) {
            self.open_set_file(set_file);
        }
    }

    /// Write the set to its own file.
    pub(in crate::window) fn write_in_place(&mut self) {
        let written = self.session.document.save_in_place();
        self.tell_saved(written);
    }

    /// Write at a path what the dialog open asks a file for; an export that takes time ends in a later tick, which says
    /// so.
    pub(in crate::window) fn write_chosen(&mut self, path: &str) {
        if let Some(written) = self.session.write_chosen(Path::new(path)) {
            self.tell_saved(written);
        }
    }

    /// Say what a save or an export said in the status, the dialog that asked for its file closed, or why it could not.
    pub(in crate::window) fn tell_saved(&mut self, written: Result<String, Refused>) {
        match written {
            Ok(said) => {
                self.session.close_file_dialog();
                self.session.tell(said);
            }
            Err(failure) => self.session.show_refusal(failure),
        }
    }
}
