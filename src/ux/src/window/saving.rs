// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Save, Save As and Quit in the window, run as the model's operations on the set's file: Save writes the set to its
//! file, first asking where it has none, saving a copy where its file is protected, and before writing over a file
//! changed elsewhere; Save As asks where through the system's chooser, which itself asks before replacing a file, and
//! saves a copy there. What a save says stands in the status; why one could not, in a dialog on the glass. Quit, and
//! the window's close button, ask first where the set has unsaved changes. An export is written into the folder chosen
//! for it, the status saying where.

use std::path::Path;

use llamatron_core::editing::refused::Refused;
use llamatron_document::saving::{save_as_offer, typed_set_path};
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::file::set_file::{QUIT, SAVE};
use llamatron_strings::errors::ERR_CANT_EXPORT_TITLE;
use llamatron_strings::messages::MSG_EXPORTED;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use crate::window::engine_request::{UiEngineRequest, UiFileChoice};
use crate::window::UiWindow;

impl UiWindow {
    /// Quit, asking first where the set has unsaved changes: quit without saving, or save and then quit; the picker's
    /// Cancel keeps the window.
    pub(crate) fn quit(&mut self) {
        self.run_on_set_file(&QUIT);
    }

    /// Quit once the set is saved, which Save then does.
    pub(crate) fn save_then_quit(&mut self) {
        self.is_quitting = true;
        self.save();
    }

    /// Run an operation on the set's file as the session holds it, such as Save or Quit.
    pub(crate) fn run_on_set_file(&mut self, operation: &'static Operation) {
        let file = self.session.document.set_file(self.session.is_drafting());
        self.run_operation(operation, Request::new(Target::File(file)));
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

    /// Save the set, asking first as its file stands.
    pub(crate) fn save(&mut self) {
        self.run_on_set_file(&SAVE);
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

    /// A file chosen in the system's chooser: a copy of the set saved there where Save As asked, an export written into
    /// the folder chosen for it, else the file opened; nothing where the chooser was closed with none.
    pub(crate) fn take_chosen(&mut self, path: Option<String>) {
        match (self.choosing.take(), path) {
            (Some(UiFileChoice::SaveAs { .. }), Some(path)) => self.save_copy_to(&path),
            (Some(UiFileChoice::ExportFolder(kind)), Some(folder)) => self.export_to(kind, &folder),
            (_, Some(path)) => self.open_set_file(path),
            (_, None) => {}
        }
    }

    /// Write the set to its own file.
    pub(in crate::window) fn write_in_place(&mut self) {
        let written = self.session.document.save_in_place();
        self.tell_saved(written);
    }

    /// Save a copy of the set at a path, given the set's suffix where it has none; refused in a dialog for the set's
    /// own protected file.
    fn save_copy_to(&mut self, typed: &str) {
        let Some(path) = typed_set_path(typed) else {
            return;
        };
        if let Some(refusal) = self.session.document.protected_copy(&path) {
            return self.show_refusal(refusal);
        }
        let written = self.session.document.save_copy(&path);
        self.tell_saved(written);
    }

    /// Write the current song's export of a kind into a folder: where it went said in the status, or why it could not
    /// in a dialog.
    fn export_to(&mut self, kind: ExportKind, folder: &str) {
        match kind.write(&self.session.document, Path::new(folder)) {
            Ok(path) => {
                let path = path.display().to_string();
                let words = [(fill::NAME, kind.label().into()), (fill::PATH, path.as_str().into())];
                self.session.tell(named(MSG_EXPORTED, &words));
            }
            Err(problem) => self.show_refusal(Refused::shown(ERR_CANT_EXPORT_TITLE, vec![problem])),
        }
    }

    /// Say what a save said in the status, or why it could not in a dialog.
    fn tell_saved(&mut self, written: Result<String, Refused>) {
        match written {
            Ok(said) => self.session.tell(said),
            Err(failure) => self.show_refusal(failure),
        }
    }
}
