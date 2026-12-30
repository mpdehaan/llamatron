// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Saving the set, for every front end: the set's file as Save and the other operations on it ask of it, the name it is
//! offered to be saved under, and the writing, with what it then says.

use std::path::Path;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_model::file::set_file::SetFile;
use llamatron_model::objects::setlist;
use llamatron_strings::text::{files, fill};
use llamatron_strings::{errors, messages, named};

use crate::error::DocumentError;
use crate::{text_of_set, write_set_text, Document};

/// The environment variable naming the person's home folder.
pub const HOME: &str = "HOME";
/// The name a set with no file yet is offered to save as.
const DEFAULT_SAVE_NAME: &str = "untitled.yml";

impl Document {
    /// The set's file as it is now, which Save, Open, New and Quit ask of.
    pub fn set_file(&self) -> SetFile {
        SetFile {
            path: self.path().map(|path| path.display().to_string()),
            is_dirty: self.is_dirty(),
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

    /// The name the set is offered to be saved under: its own file's, or an untitled set's.
    pub fn offered_name(&self) -> String {
        self.file_name().unwrap_or_else(|| DEFAULT_SAVE_NAME.to_string())
    }

    /// Refuses the set's own protected file as the place to save the set.
    pub fn refuse_protected(&self, path: &Path) -> Result<(), Refused> {
        if !self.file_is_protected(Some(path)) {
            return Ok(());
        }
        let name = self.offered_name();
        let said = named(files::ERR_SET_PROTECTED, &[(fill::NAME, name.as_str().into())]);
        Err(Refused::said(said))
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
