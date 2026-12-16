// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a program does as a person starts it, whichever front end it opens: the sound sent to the computer's output,
//! and the set it opens. Tests and tools never call this, so that they play silently.

use std::path::Path;

use llamatron_backend::protocol::live::SoundOutput;
use llamatron_document::{Document, LoadedDocument};

use crate::playback::realtime::backend::send_sound_to;

/// Send the run's sound and MIDI to the computer's outputs: the sound to the output named, else the default one. The
/// one place a sound output device is chosen.
pub fn choose_sound_output(name: Option<String>) {
    send_sound_to(SoundOutput::Device(name));
}

/// The set a program opens: the one named, with the note an older file's conversion gives, refused with its path; else
/// a new set.
pub fn open_at_start(path: Option<&Path>) -> Result<LoadedDocument, String> {
    match path {
        Some(path) => {
            Document::open_with_note(path).map_err(|error| format!("{}: {error}", path.display()))
        }
        None => Ok(LoadedDocument { document: Document::new_set()?, note: None }),
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::open_at_start;
    use crate::testing::fixtures::{arena_rock, empty_set, wizard_song};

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
        assert!(open_at_start(Some(&path)).is_err_and(|refusal| refusal.contains(&shown)));
    }
}
