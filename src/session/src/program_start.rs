// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set a program opens as a person starts it, whichever front end it opens, the global settings it is edited
//! under, and the tracks of it that cannot play.

use std::io::IsTerminal;
use std::path::{Path, PathBuf};

use llamatron_core::editing::refused::Refused;
use llamatron_document::global_file::GlobalFile;
use llamatron_document::{Document, LoadedDocument};
use llamatron_playback::unplayable_tracks::unplayable_tracks;
use llamatron_strings::errors::ERR_CANT_PLAY_TITLE;
use llamatron_strings::traits::MSG_CLAUSE_JOIN;

use crate::error::SessionError;
use crate::set_session::SetSession;

/// The folder the program was started in, where it was started from a terminal; none where it was started from the
/// desktop, which gives it no terminal.
pub(crate) fn terminal_folder() -> Option<PathBuf> {
    if !std::io::stdin().is_terminal() {
        return None;
    }
    std::env::current_dir().ok()
}

impl SetSession {
    /// Edit every set under the global settings and with the MIDI devices of the person running the program, as the files
    /// of their home folder save them.
    pub fn use_home_global_settings(&mut self) {
        match GlobalFile::at_home() {
            Ok(file) => self.use_global_file(file),
            Err(error) => self.tell(error.into_message()),
        }
    }

    /// Edit every set under the global settings and with the MIDI devices of a file from now on, and play through the
    /// sound output they choose; why any of the two could not be read is told on the status line.
    pub fn use_global_file(&mut self, file: GlobalFile) {
        let refusals = file.refusals().join(MSG_CLAUSE_JOIN);
        self.document.use_global_file(file);
        self.follow_sound_output();
        if !refusals.is_empty() {
            self.tell(refusals);
        }
    }

    /// Say in a dialog how many tracks of the set just opened cannot play, and why; nothing where each can (3693).
    pub fn tell_unplayable_tracks(&mut self) {
        let lines = unplayable_tracks(&self.document);
        if !lines.is_empty() {
            self.show_refusal(Refused::shown(ERR_CANT_PLAY_TITLE, lines));
        }
    }
}

/// The set a program opens: the one named, with the note an older file's conversion gives, refused with its path; else
/// a new set.
pub fn open_at_start(path: Option<&Path>) -> Result<LoadedDocument, SessionError> {
    match path {
        Some(path) => Document::open_with_note(path).map_err(|error| {
            SessionError::new(format!("{}: {}", path.display(), error.into_message()))
        }),
        None => Ok(LoadedDocument { document: Document::new_set()?, note: None }),
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use llamatron_document::testing::fixtures::{arena_rock, empty_set, wizard_song};

    use super::open_at_start;
    use crate::error::SessionError;

    /// Where the tests save the sets they open, in the top folder's scratch folder, which git ignores.
    const WORKING_FOLDER: &str = "../../scratch/program_start_tests";
    const SEED: i64 = 3;

    fn saved_path(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(WORKING_FOLDER).join(name)
    }

    /// A program opens the set named as it was saved, and a new set where none is named, both with nothing to note.
    #[test]
    fn a_program_opens_the_set_named_and_else_a_new_set() {
        let path = saved_path("wizard_song.yml");
        let mut saved = wizard_song(arena_rock(), SEED);
        saved.save(&path).expect("the set saves");
        let opened = open_at_start(Some(&path)).expect("the set opens");
        assert_eq!(opened.document.file_text(), saved.file_text());
        assert_eq!(opened.note, None);
        let new = open_at_start(None).expect("a new set");
        let songs = |document: &llamatron_document::Document| document.setlist().song_names().len();
        assert_eq!(songs(&new.document), songs(&empty_set()));
        assert_eq!(new.document.path(), None);
    }

    /// A set that is not there is refused with its path, so that the person sees which file was meant.
    #[test]
    fn a_set_that_is_not_there_is_refused_with_its_path() {
        let path = saved_path("no such set.yml");
        let shown = path.display().to_string();
        let refused = open_at_start(Some(&path)).map_err(SessionError::into_message);
        assert!(refused.is_err_and(|refusal| refusal.contains(&shown)));
    }
}
