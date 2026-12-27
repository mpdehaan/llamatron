// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The starts and ends of the notes the test synth receives, written to a file in its bundle's folder as it receives
//! each, in the order it receives them, and read back by a test, so that a test sees what the plugin was sent, live or
//! offline.

use std::collections::BTreeSet;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::constants::{NOTE_END, NOTE_START, RECEIVED_NOTES};

/// The folder the plugin's bundle is in, once its library has been entered.
static BUNDLE_FOLDER: OnceLock<PathBuf> = OnceLock::new();

/// Whether a note starts or ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReceivedEvent {
    Start,
    End,
}

impl ReceivedEvent {
    /// The word that a line of the file starts with.
    fn word(self) -> &'static str {
        match self {
            ReceivedEvent::Start => NOTE_START,
            ReceivedEvent::End => NOTE_END,
        }
    }
}

/// A note's start or end that the test synth received: which of the two, and its pitch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ReceivedNote {
    pub(crate) event: ReceivedEvent,
    pub(crate) pitch: i16,
}

/// Remember the folder of the bundle the library was entered from.
pub(crate) fn remember_bundle(bundle: &Path) {
    if let Some(folder) = bundle.parent() {
        let _ = BUNDLE_FOLDER.set(folder.to_path_buf());
    }
}

/// Add a note's start or end to the file of the notes received, where the bundle's folder is known, the line written at
/// once, so that no reader finds a part of it.
pub(crate) fn record_received(note: ReceivedNote) {
    let Some(folder) = BUNDLE_FOLDER.get() else {
        return;
    };
    let file = fs::OpenOptions::new().create(true).append(true).open(folder.join(RECEIVED_NOTES));
    if let Ok(mut file) = file {
        let line = format!("{} {}\n", note.event.word(), note.pitch);
        let _ = file.write_all(line.as_bytes());
    }
}

/// The pitches of the notes' starts that the test synth whose bundle is in a folder has received, in the order it
/// received them; none before it receives one.
pub fn received_pitches(folder: &Path) -> Vec<i16> {
    let starts = |note: &ReceivedNote| note.event == ReceivedEvent::Start;
    received(folder).iter().filter(|note| starts(note)).map(|note| note.pitch).collect()
}

/// Whether a note the test synth whose bundle is in a folder received has not ended yet. Since a Stop ends each note
/// that sounds, and the notes sent before the Stop are received before those ends, a plugin with no note sounding after
/// a Stop has received all that was sent before it.
pub fn has_sounding_note(folder: &Path) -> bool {
    let mut sounding = BTreeSet::new();
    for note in received(folder) {
        match note.event {
            ReceivedEvent::Start => sounding.insert(note.pitch),
            ReceivedEvent::End => sounding.remove(&note.pitch),
        };
    }
    !sounding.is_empty()
}

/// Every start and end in the file of the notes received, in the order received.
fn received(folder: &Path) -> Vec<ReceivedNote> {
    let text = fs::read_to_string(folder.join(RECEIVED_NOTES)).unwrap_or_default();
    text.lines().filter_map(read_note).collect()
}

/// One line of the file: whether the note starts or ends, and its pitch.
fn read_note(line: &str) -> Option<ReceivedNote> {
    let (word, pitch) = line.split_once(' ')?;
    let event =
        [ReceivedEvent::Start, ReceivedEvent::End].into_iter().find(|one| one.word() == word)?;
    Some(ReceivedNote { event, pitch: pitch.parse().ok()? })
}
