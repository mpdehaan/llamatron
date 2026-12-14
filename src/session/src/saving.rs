// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Saving the set, for every front end: what Save does next, as the set has a file or none, is protected, matches its
//! file or was changed elsewhere; the questions it asks first; the file a typed name saves to; and the writing, with
//! what it then says.

use std::path::{Path, PathBuf};

use llamatron_model::file::constants::file_format;
use llamatron_strings::{errors, messages};

use crate::constants::environment;
use crate::prelude::*;
use crate::set_session::SetSession;

/// The name a set with no file yet is offered to save as, in the songs folder.
const DEFAULT_SAVE_NAME: &str = "untitled.yml";
/// What a set's file's name ends with; a typed name without one of them is given the first.
pub const SET_SUFFIXES: [&str; 2] = [".yml", ".yaml"];
/// The mark that stands for the home folder at the start of a typed path.
const HOME_MARK: char = '~';
/// What follows the home mark where it names a folder under it.
const FOLDER_MARK: char = '/';

/// A dialog Save shows: a question it asks first, or why it could not save; its title and its lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveDialog {
    pub title: &'static str,
    pub lines: Vec<String>,
}

/// What Save does next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveStep {
    /// Nothing is saved, for a reason said, as while the song wizard's notes are open.
    Refused(String),
    /// The set has no file yet: Save As asks where.
    SaveAs,
    /// The set's file is protected: the question whether to save a copy, YES going on to Save As.
    AskCopy(SaveDialog),
    /// The file already holds the set as it is, which is said; nothing is written.
    Unchanged(String),
    /// The file was changed since it was opened or saved here: the question whether to write over it.
    AskOverwrite(SaveDialog),
    /// The set is written to its file.
    Write,
}

impl SetSession {
    /// What Save does next. A file that already holds the set marks it saved.
    pub fn save_step(&mut self) -> SaveStep {
        if self.is_drafting() {
            return SaveStep::Refused(messages::MSG_DRAFT_HELD.to_string());
        }
        let document = &mut self.document;
        let Some(path) = document.path().map(Path::to_path_buf) else {
            return SaveStep::SaveAs;
        };
        let words = [(fill::PATH, path.display().to_string().as_str().into())];
        if document.file_is_protected(None) {
            let lines = vec![
                named(messages::MSG_PROTECTED_EXPLAINED, &words),
                messages::MSG_PROTECTED_SAVE_COPY_QUESTION.to_string(),
            ];
            return SaveStep::AskCopy(SaveDialog { title: messages::MSG_PROTECTED_TITLE, lines });
        }
        if document.mark_saved_if_file_matches() {
            return SaveStep::Unchanged(named(messages::MSG_FILE_UNCHANGED, &words));
        }
        if document.file_changed_elsewhere() {
            let lines = vec![named(messages::MSG_FILE_CHANGED_ELSEWHERE_QUESTION, &words)];
            let title = messages::MSG_FILE_CHANGED_ELSEWHERE_TITLE;
            return SaveStep::AskOverwrite(SaveDialog { title, lines });
        }
        SaveStep::Write
    }

    /// Write the set to its own file; what that says, or why it could not.
    pub fn save_in_place(&mut self) -> Result<String, SaveDialog> {
        let Some(path) = self.document.path().map(Path::to_path_buf) else {
            return Ok(String::new());
        };
        let written = self.document.save(&path);
        said_of(written, &path)
    }

    /// Write the set as a copy at a path, which is not protected; what that says, or why it could not.
    pub fn save_copy(&mut self, path: &Path) -> Result<String, SaveDialog> {
        let written = self.document.save_as(path);
        said_of(written, path)
    }
}

/// What a writing of the set at a path says: that it was saved, or why not.
fn said_of(written: Result<(), String>, path: &Path) -> Result<String, SaveDialog> {
    let path_text = path.display().to_string();
    match written {
        Ok(()) => Ok(named(messages::MSG_SAVED, &[(fill::PATH, path_text.as_str().into())])),
        Err(error) => {
            let words =
                [(fill::PATH, path_text.as_str().into()), (fill::ERROR, error.as_str().into())];
            let lines = vec![named(errors::ERR_CANT_SAVE, &words)];
            Err(SaveDialog { title: errors::ERR_CANT_SAVE_TITLE, lines })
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
    if !SET_SUFFIXES.iter().any(|suffix| lowercase.ends_with(suffix)) {
        path.push_str(SET_SUFFIXES[0]);
    }
    Some(PathBuf::from(path))
}

/// Why a copy of the set cannot be saved at a path: the set's own protected file; none where it can.
pub fn protected_copy(session: &SetSession, path: &Path) -> Option<SaveDialog> {
    if !session.document.file_is_protected(Some(path)) {
        return None;
    }
    let path_text = path.display().to_string();
    let lines = vec![
        named(messages::MSG_PROTECTED_EXPLAINED, &[(fill::PATH, path_text.as_str().into())]),
        messages::MSG_PROTECTED_CHOOSE_ANOTHER_NAME.to_string(),
    ];
    Some(SaveDialog { title: messages::MSG_PROTECTED_TITLE, lines })
}

/// The question before a copy of the set writes over another file there already; none where there is none.
pub fn replace_question(session: &SetSession, path: &Path) -> Option<SaveDialog> {
    if Some(path) == session.document.path() || !path.exists() {
        return None;
    }
    let path_text = path.display().to_string();
    let lines = vec![named(
        messages::MSG_REPLACE_FILE_QUESTION,
        &[(fill::PATH, path_text.as_str().into())],
    )];
    Some(SaveDialog { title: messages::MSG_REPLACE_FILE_TITLE, lines })
}

/// A typed path with the home mark at its start read as the home folder.
fn expand_home(typed: &str) -> String {
    match (typed.strip_prefix(HOME_MARK), std::env::var(environment::HOME)) {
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
