// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The system's file chooser as the session waits on its answer, what the path chosen leads to, and quitting that
//! waits on the set being saved.

use std::path::{Path, PathBuf};

use llamatron_core::editing::refused::Refused;
use llamatron_document::saving::{save_as_offer, typed_set_path};
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_importers::import::{is_midi_file, MidiImport, MIDI_EXTENSIONS};
use llamatron_importers::import_dialog::ImportDialog;
use llamatron_model::commands::outcome::ProgramRequest;
use llamatron_model::commands::pending_object::SharedPending;
use llamatron_model::file::constants::file_format::SET_EXTENSIONS;
use llamatron_model::file::exports::FolderExport;
use llamatron_model::file::set_file::SavedCopy;
use llamatron_strings::errors::{ERR_CANT_EXPORT_TITLE, ERR_CANT_IMPORT_TITLE, ERR_CANT_READ_MIDI};
use llamatron_strings::messages::MSG_EXPORTED;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use crate::set_session::SetSession;

/// What the system's chooser is asked for: a set file to open, starting in a folder where one is given; a MIDI file to
/// import, of its extensions, starting in that folder too; a file to save a copy as, offered first; or the folder an
/// export of a kind goes to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileChoice {
    Open { folder: Option<PathBuf>, extension: &'static str },
    Import { folder: Option<PathBuf>, extensions: &'static [&'static str] },
    SaveAs { offer: PathBuf },
    ExportFolder(ExportKind),
}

/// What a path chosen led to: a copy of the set to save there, or why it cannot be; an export to write into the folder
/// chosen; or a set file to open.
pub enum Chosen {
    Copy(SavedCopy),
    Refused(Refused),
    Export(FolderExport),
    SetFile(String),
}

/// The copy to save at the path a typed name saves to. The system's chooser asked about a file of the typed name
/// itself, so that only one the name was completed to is still to ask about.
fn copy_at(path: &Path, typed: &str) -> SavedCopy {
    let overwrites = path != Path::new(typed) && path.exists();
    SavedCopy { path: path.display().to_string(), overwrites }
}

impl SetSession {
    /// The chooser a program request asks for, waiting on its answer; none for a request that chooses no file.
    pub fn choose_file(&mut self, request: &ProgramRequest) -> Option<FileChoice> {
        let choice = match request {
            ProgramRequest::ChooseSetFile => {
                FileChoice::Open { folder: self.open_folder.clone(), extension: SET_EXTENSIONS[0] }
            }
            ProgramRequest::ChooseMidiFile => FileChoice::Import {
                folder: self.open_folder.clone(),
                extensions: &MIDI_EXTENSIONS,
            },
            ProgramRequest::ChooseSavePath => {
                FileChoice::SaveAs { offer: save_as_offer(self.document.path()) }
            }
            ProgramRequest::Export(key) => FileChoice::ExportFolder(ExportKind::of_key(key)?),
            _ => return None,
        };
        self.choosing = Some(choice.clone());
        Some(choice)
    }

    /// The chooser's answer: a copy of the set to save there unless it is the set's own protected file, an export to write
    /// into the folder, a MIDI file's import asked (`offer_import`), else the set file to open; none where it closed
    /// with no path, or the path has no name, and for an import.
    pub fn take_chosen(&mut self, path: Option<String>) -> Option<Chosen> {
        match (self.choosing.take(), path?) {
            (Some(FileChoice::Import { .. }), path) => {
                self.offer_import(Path::new(&path));
                None
            }
            (Some(FileChoice::SaveAs { .. }), typed) => {
                let path = typed_set_path(&typed)?;
                let refused = self.document.protected_copy(&path).map(Chosen::Refused);
                Some(refused.unwrap_or_else(|| Chosen::Copy(copy_at(&path, &typed))))
            }
            (Some(FileChoice::ExportFolder(kind)), folder) => {
                Some(Chosen::Export(self.folder_export(kind, folder)))
            }
            (_, path) => Some(Chosen::SetFile(path)),
        }
    }

    /// A file dropped on the window: a MIDI file's import asked, as for one chosen for Import MIDI; any other the set
    /// file to open.
    pub fn take_dropped(&mut self, path: String) -> Option<Chosen> {
        if is_midi_file(Path::new(&path)) {
            self.offer_import(Path::new(&path));
            return None;
        }
        Some(Chosen::SetFile(path))
    }

    /// The current song's export of a kind into a folder, with the file it writes over where a person is asked about
    /// it: a kind they work in, in a file not yet written over in this session (3691 A).
    fn folder_export(&self, kind: ExportKind, folder: String) -> FolderExport {
        let is_asked = |file: &PathBuf| {
            kind.asks_before_overwriting() && !self.overwritten_exports.contains(file)
        };
        let existing = kind.existing(&self.document, Path::new(&folder)).filter(is_asked);
        let overwritten = existing.map(|file| file.display().to_string());
        FolderExport { key: kind.key(), folder, overwritten }
    }

    /// Write the current song's export of a kind, by its key, into a folder, a file there written over and not asked
    /// about again in this session: what it said, or why it could not; none for a key of no kind.
    pub fn write_export(&mut self, key: &str, folder: &str) -> Option<Result<String, Refused>> {
        let kind = ExportKind::of_key(key)?;
        let path = Path::new(folder);
        self.overwritten_exports.extend(kind.existing(&self.document, path));
        let words = [(fill::KIND, kind.word().into()), (fill::PATH, folder.into())];
        let written = kind.write(&self.document, path).map(|_| named(MSG_EXPORTED, &words));
        Some(
            written.map_err(|problem| {
                Refused::shown(ERR_CANT_EXPORT_TITLE, vec![problem.into_message()])
            }),
        )
    }

    /// Open the Import MIDI dialog on a MIDI file, its song named by the file's name without its extension, as the text
    /// UI offered it; a file that cannot be read as MIDI refused under its title, saying why.
    fn offer_import(&mut self, path: &Path) {
        let read = std::fs::read(path)
            .map_err(|problem| problem.to_string())
            .and_then(|bytes| MidiImport::new(&bytes).map_err(|problem| problem.0));
        match read {
            Ok(import) => {
                let song = path.file_stem().map(|stem| stem.to_string_lossy()).unwrap_or_default();
                let dialog = ImportDialog::new(import, &song, self.document.setlist());
                self.open_settings_dialog(SharedPending::new(dialog));
            }
            Err(problem) => {
                let file = path.file_name().map(|name| name.to_string_lossy()).unwrap_or_default();
                let words =
                    [(fill::FILE, file.as_ref().into()), (fill::PROBLEM, problem.as_str().into())];
                let said = named(ERR_CANT_READ_MIDI, &words);
                self.show_refusal(Refused::shown(ERR_CANT_IMPORT_TITLE, vec![said]));
            }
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
