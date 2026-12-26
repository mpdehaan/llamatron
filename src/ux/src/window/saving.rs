// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Save, Save As and Quit in the window, run as the model's operations on the set's file, and the system chooser's
//! answer: what a save or an export says stands in the status; why one could not, in a dialog on the glass.

use std::path::Path;

use llamatron_core::editing::refused::Refused;
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::file::exports::EXPORT_TO_FOLDER;
use llamatron_model::file::set_file::{QUIT, SAVE, SAVE_COPY};
use llamatron_session::file_chooser::Chosen;

use crate::window::UiWindow;

impl UiWindow {
    /// Quit, asking first where the set has unsaved changes: quit without saving, or save and then quit; the picker's
    /// Cancel keeps the window.
    pub(crate) fn quit(&mut self) {
        self.run_on_set_file(&QUIT);
    }

    /// Run an operation on the set's file as the session holds it, such as Save or Quit.
    pub(crate) fn run_on_set_file(&mut self, operation: &'static Operation) {
        self.run_operation(operation, Request::new(Target::File(self.session.set_file())));
    }

    /// Save the set, asking first as its file stands.
    pub(crate) fn save(&mut self) {
        self.run_on_set_file(&SAVE);
    }

    /// A file chosen in the system's chooser.
    pub(crate) fn take_chosen(&mut self, path: Option<String>) {
        let chosen = self.session.take_chosen(path);
        self.act_on_file(chosen);
    }

    /// A file dropped on the window.
    pub(crate) fn take_dropped(&mut self, path: String) {
        let dropped = self.session.take_dropped(path);
        self.act_on_file(dropped);
    }

    /// Do what a file chosen or dropped led to: a copy of the set saved, or why it cannot be; an export written; or the
    /// set file opened.
    fn act_on_file(&mut self, chosen: Option<Chosen>) {
        match chosen {
            Some(Chosen::Copy(copy)) => {
                self.run_operation(&SAVE_COPY, Request::new(Target::SavingCopy(copy)));
            }
            Some(Chosen::Refused(refused)) => self.session.show_refusal(refused),
            Some(Chosen::Export(export)) => {
                self.run_operation(&EXPORT_TO_FOLDER, Request::new(Target::Exporting(export)));
            }
            Some(Chosen::SetFile(path)) => self.open_set_file(path),
            None => {}
        }
    }

    /// Write the set to its own file.
    pub(in crate::window) fn write_in_place(&mut self) {
        let written = self.session.document.save_in_place();
        self.tell_saved(written);
    }

    /// Write the set as a copy at a path.
    pub(in crate::window) fn write_copy(&mut self, path: &str) {
        let written = self.session.document.save_copy(Path::new(path));
        self.tell_saved(written);
    }

    /// Write an export of a kind, by its key, into a folder; one that takes time ends in a later tick, which says so.
    pub(in crate::window) fn write_export(&mut self, key: &str, folder: &str) {
        let Some(kind) = ExportKind::of_key(key) else { return };
        if let Some(ended) = self.session.write_export(kind, Path::new(folder)) {
            self.tell_saved(ended.into_status());
        }
    }

    /// Say what a save or an export said in the status, or why it could not in a dialog.
    pub(in crate::window) fn tell_saved(&mut self, written: Result<String, Refused>) {
        match written {
            Ok(said) => self.session.tell(said),
            Err(failure) => self.session.show_refusal(failure),
        }
    }
}
