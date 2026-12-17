// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The system's file chooser as the session waits on its answer, what the path chosen leads to, and quitting that
//! waits on the set being saved.

use std::path::{Path, PathBuf};

use llamatron_core::editing::refused::Refused;
use llamatron_document::saving::{save_as_offer, typed_set_path};
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_model::commands::outcome::ProgramRequest;
use llamatron_model::file::constants::file_format::SET_EXTENSIONS;
use llamatron_strings::errors::ERR_CANT_EXPORT_TITLE;
use llamatron_strings::messages::MSG_EXPORTED;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use crate::set_session::SetSession;

/// What the system's chooser is asked for: a set file to open, starting in a folder where one is given; a file to save
/// a copy as, offered first; or the folder an export of a kind goes to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileChoice {
    Open { folder: Option<PathBuf>, extension: &'static str },
    SaveAs { offer: PathBuf },
    ExportFolder(ExportKind),
}

/// What a path chosen led to: what a save or an export said, or why it could not; or a set file to open.
pub enum Chosen {
    Written(Result<String, Refused>),
    SetFile(String),
}

impl SetSession {
    /// The chooser a program request asks for, waiting on its answer; none for a request that chooses no file.
    pub fn choose_file(&mut self, request: &ProgramRequest) -> Option<FileChoice> {
        let choice = match request {
            ProgramRequest::ChooseSetFile => {
                FileChoice::Open { folder: self.open_folder.clone(), extension: SET_EXTENSIONS[0] }
            }
            ProgramRequest::ChooseSavePath => {
                FileChoice::SaveAs { offer: save_as_offer(self.document.path()) }
            }
            ProgramRequest::Export(key) => FileChoice::ExportFolder(ExportKind::of_key(key)?),
            _ => return None,
        };
        self.choosing = Some(choice.clone());
        Some(choice)
    }

    /// The chooser's answer: a copy of the set saved there unless it is the set's own protected file, an export written
    /// into the folder, else the set file to open; none where it closed with no path, or the path has no name.
    pub fn take_chosen(&mut self, path: Option<String>) -> Option<Chosen> {
        match (self.choosing.take(), path?) {
            (Some(FileChoice::SaveAs { .. }), typed) => {
                let path = typed_set_path(&typed)?;
                let refused = self.document.protected_copy(&path).map(Err);
                Some(Chosen::Written(refused.unwrap_or_else(|| self.document.save_copy(&path))))
            }
            (Some(FileChoice::ExportFolder(kind)), folder) => {
                Some(Chosen::Written(self.export_to(kind, &folder)))
            }
            (_, path) => Some(Chosen::SetFile(path)),
        }
    }

    /// Write the current song's export of a kind into a folder: what it said, or why it could not.
    fn export_to(&self, kind: ExportKind, folder: &str) -> Result<String, Refused> {
        let words = [(fill::KIND, kind.word().into()), (fill::PATH, folder.into())];
        match kind.write(&self.document, Path::new(folder)) {
            Ok(_) => Ok(named(MSG_EXPORTED, &words)),
            Err(problem) => Err(Refused::shown(ERR_CANT_EXPORT_TITLE, vec![problem])),
        }
    }

    /// Quit once the set is saved.
    pub fn quit_once_saved(&mut self) {
        self.is_quitting = true;
    }

    /// After an input: whether the program quits now, quitting once saved and the set saved. Quitting is given up where
    /// saving stopped short, with no dialog or chooser left open to answer.
    pub fn go_on_quitting(&mut self) -> bool {
        let is_saved = self.is_quitting && !self.document.is_dirty();
        let is_asking = self.dialog.is_some() || self.prompt.is_some() || self.choosing.is_some();
        if is_saved || !is_asking {
            self.is_quitting = false;
        }
        is_saved
    }
}
