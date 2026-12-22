// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Saving the set, for every front end: the set's file as Save and the other operations on it ask of it, the file a
//! typed name saves to, and the writing, with what it then says.

use std::path::{Path, PathBuf};

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_model::file::constants::file_format;
use llamatron_model::file::set_file::SetFile;
use llamatron_model::objects::setlist;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, messages, named};

use crate::error::DocumentError;
use crate::{text_of_set, write_set_text, Document};

/// The environment variable naming the person's home folder.
pub const HOME: &str = "HOME";
/// The name a set with no file yet is offered to save as, in the songs folder.
const DEFAULT_SAVE_NAME: &str = "untitled.yml";
/// What stands between a file's name and its extension.
const EXTENSION_MARK: char = '.';
/// The mark that stands for the home folder at the start of a typed path.
const HOME_MARK: char = '~';
/// What follows the home mark where it names a folder under it.
const FOLDER_MARK: char = '/';

impl Document {
    /// The set's file as it stands, which Save, Open, New and Quit ask of, with whether a draft is held over the set.
    pub fn set_file(&self, is_drafting: bool) -> SetFile {
        SetFile {
            path: self.path().map(|path| path.display().to_string()),
            is_dirty: self.is_dirty(),
            is_drafting,
            is_protected: self.file_is_protected(None),
            holds_set: self.file_holds_set(),
            is_changed_elsewhere: self.file_changed_elsewhere(),
        }
    }

    /// Write the set to its own file; what that says, or why it could not.
    pub fn save_in_place(&mut self) -> Result<String, Refused> {
        let Some(path) = self.path().map(Path::to_path_buf) else {
            return Ok(String::new());
        };
        let written = self.save(&path);
        said_of(written, &path)
    }

    /// Write the set as a copy at a path, which is not protected where it is not the set's own file; what that says,
    /// or why it could not.
    pub fn save_copy(&mut self, path: &Path) -> Result<String, Refused> {
        let leaves_protected =
            self.setlist.get(&setlist::PROTECTED) && self.path.is_some() && !self.is_own_file(path);
        let written = if leaves_protected { self.save_unprotected(path) } else { self.save(path) };
        said_of(written, path)
    }

    /// Write the set to another file than its protected one, unprotected; once it is written, the set and every step of
    /// its undo history are unprotected too, and until then nothing of them is changed.
    fn save_unprotected(&mut self, path: &Path) -> Result<(), DocumentError> {
        let mut unprotected = self.setlist.clone();
        unprotected.unset(&setlist::PROTECTED);
        write_set_text(&text_of_set(&unprotected), path)?;
        for step in self.history.copies_mut() {
            step.set.unset(&setlist::PROTECTED);
        }
        self.setlist = unprotected;
        self.set_saved_at(path);
        Ok(())
    }

    /// Why a copy of the set cannot be saved at a path: the set's own protected file; none where it can.
    pub fn protected_copy(&self, path: &Path) -> Option<Refused> {
        if !self.file_is_protected(Some(path)) {
            return None;
        }
        let path_text = path.display().to_string();
        let lines = vec![
            named(messages::MSG_PROTECTED_EXPLAINED, &[(fill::PATH, path_text.as_str().into())]),
            messages::MSG_PROTECTED_CHOOSE_ANOTHER_NAME.to_string(),
        ];
        Some(Refused::shown(messages::MSG_PROTECTED_TITLE, lines))
    }
}

/// What a writing of the set at a path says: that it was saved, or why not.
fn said_of(written: Result<(), DocumentError>, path: &Path) -> Result<String, Refused> {
    let path_text = path.display().to_string();
    match written {
        Ok(()) => Ok(named(messages::MSG_SAVED, &[(fill::PATH, path_text.as_str().into())])),
        Err(error) => {
            let words = [
                (fill::PATH, path_text.as_str().into()),
                (fill::ERROR, error.into_message().into()),
            ];
            let lines = vec![named(errors::ERR_CANT_SAVE, &words)];
            Err(Refused::shown(errors::ERR_CANT_SAVE_TITLE, lines))
        }
    }
}

/// The path Save As offers first: the set's own file, else an untitled set in the songs folder.
pub fn save_as_offer(path: Option<&Path>) -> PathBuf {
    path.map_or_else(
        || Path::new(file_format::SetSectionWords::SONGS).join(DEFAULT_SAVE_NAME),
        Path::to_path_buf,
    )
}

/// The set file a typed name saves to: the home mark at its start the home folder, and the set's suffix added where it
/// has none; none for a name of nothing but blanks.
pub fn typed_set_path(typed: &str) -> Option<PathBuf> {
    let typed = typed.trim();
    if typed.is_empty() {
        return None;
    }
    let mut path = expand_home(typed);
    let lowercase = path.to_lowercase();
    let extension = lowercase.rsplit_once(EXTENSION_MARK).map(|(_, extension)| extension);
    let extensions = file_format::SET_EXTENSIONS;
    if !extension.is_some_and(|extension| extensions.contains(&extension)) {
        path.push(EXTENSION_MARK);
        path.push_str(extensions[0]);
    }
    Some(PathBuf::from(path))
}

/// A typed path with the home mark at its start read as the home folder.
fn expand_home(typed: &str) -> String {
    match (typed.strip_prefix(HOME_MARK), std::env::var(HOME)) {
        (Some(rest), Ok(home)) if rest.is_empty() || rest.starts_with(FOLDER_MARK) => {
            format!("{home}{rest}")
        }
        _ => typed.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A typed name is given the set's suffix where it has none, and keeps either suffix it has; blanks name nothing.
    #[test]
    fn a_typed_name_saves_to_a_set_file_of_that_name() {
        assert_eq!(typed_set_path(" song "), Some(PathBuf::from("song.yml")));
        assert_eq!(typed_set_path("song.YAML"), Some(PathBuf::from("song.YAML")));
        assert_eq!(typed_set_path("   "), None);
    }
}
