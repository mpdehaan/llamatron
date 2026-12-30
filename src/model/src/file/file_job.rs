// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the program asks a file or a folder for, as the dialog that asks shows it: its title, the files it lists, its
//! main button, and whether it writes.

use llamatron_strings::text::files;
use llamatron_strings::text::labels::PageName;

use crate::commands::bars::{Bar, CANCEL_FIRST_BUTTONS, WRITE_FILE_BUTTONS};
use crate::commands::command::Command;
use crate::file::constants::file_format::SET_EXTENSIONS;
use crate::file::constants::midi_extensions::MIDI_EXTENSIONS;

/// A kind of file the dialog lists: its name as the line that counts the others says it, the extensions its files'
/// names end with, the first the one a typed name without one is given, and what is said of a folder with none of them.
#[derive(Debug, PartialEq, Eq)]
pub struct FileKind {
    pub name: &'static str,
    pub extensions: &'static [&'static str],
    pub none_in_folder: &'static str,
}

/// The set files.
pub static SET_FILES: FileKind = FileKind {
    name: files::MSG_SETS,
    extensions: &SET_EXTENSIONS,
    none_in_folder: files::MSG_NO_SET_IN_FOLDER,
};

/// The MIDI files.
pub static MIDI_FILES: FileKind = FileKind {
    name: files::MSG_MIDI,
    extensions: &MIDI_EXTENSIONS,
    none_in_folder: files::MSG_NO_MIDI_IN_FOLDER,
};

impl FileKind {
    /// Whether a file is of the kind by its name, its extension in capitals or not.
    pub fn is_name_of(&self, name: &str) -> bool {
        let extension = name.rsplit_once('.').map(|(_, extension)| extension);
        extension.is_some_and(|named| {
            self.extensions.iter().any(|each| named.eq_ignore_ascii_case(each))
        })
    }
}

/// What the dialog lists beside the folders: the files of a kind, or no file, where a folder is chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListedFiles {
    OfKind(&'static FileKind),
    None,
}

/// Whether a job reads the file chosen or writes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileUse {
    Reads,
    Writes,
}

/// What a file or a folder is asked for: the command that asks, whose icon is in the title and whose button is lit
/// while it asks; the title; the files listed; the title of the main button; and whether it reads or writes.
#[derive(Debug, PartialEq, Eq)]
pub struct FileJob {
    pub command: Command,
    pub title: &'static str,
    pub listed: ListedFiles,
    pub accept: &'static str,
    pub usage: FileUse,
}

/// The set file to open.
pub static OPEN_SET: FileJob = FileJob {
    command: Command::Open,
    title: files::MSG_OPEN_SET_TITLE,
    listed: ListedFiles::OfKind(&SET_FILES),
    accept: PageName::OPEN,
    usage: FileUse::Reads,
};

/// The file the set is saved in.
pub static SAVE_SET: FileJob = FileJob {
    command: Command::Save,
    title: files::MSG_SAVE_SET_TITLE,
    listed: ListedFiles::OfKind(&SET_FILES),
    accept: PageName::SAVE,
    usage: FileUse::Writes,
};

impl FileJob {
    /// The buttons under the dialog: a new folder made only where the job writes.
    pub fn buttons(&self) -> Bar {
        match self.usage {
            FileUse::Reads => CANCEL_FIRST_BUTTONS,
            FileUse::Writes => WRITE_FILE_BUTTONS,
        }
    }

    /// What is said of a folder with none of the files listed; none where a folder is chosen.
    pub fn none_in_folder(&self) -> Option<&'static str> {
        match self.listed {
            ListedFiles::OfKind(kind) => Some(kind.none_in_folder),
            ListedFiles::None => None,
        }
    }
}

/// A file, or a folder of files, a job writes, by its path, and whether something it writes is there already.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WrittenFile {
    pub job: &'static FileJob,
    pub path: String,
    pub exists: bool,
}
