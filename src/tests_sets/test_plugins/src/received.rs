// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a test plugin was asked to do, written to files in its bundle's folder as it happens and read back by a test:
//! the notes the test synth received, live or offline, and each time either test plugin was loaded.

use std::fmt::Display;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::bundles::TestPluginKind;
use crate::constants::{LOADED_PLUGINS, RECEIVED_NOTES};

/// The folder the plugin's bundle is in, once its library has been entered.
static BUNDLE_FOLDER: OnceLock<PathBuf> = OnceLock::new();

/// A note's start the test synth received: its pitch, and the sample it starts at, counted from the first span.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReceivedNote {
    pub pitch: i16,
    pub sample: i64,
}

/// Remember the folder of the bundle the library was entered from.
pub(crate) fn remember_bundle(bundle: &Path) {
    if let Some(folder) = bundle.parent() {
        let _ = BUNDLE_FOLDER.set(folder.to_path_buf());
    }
}

/// Add a line to a file of the bundle's folder, where the folder is known.
fn append_line(file: &str, line: impl Display) {
    let Some(folder) = BUNDLE_FOLDER.get() else {
        return;
    };
    let file = fs::OpenOptions::new().create(true).append(true).open(folder.join(file));
    if let Ok(mut file) = file {
        let _ = writeln!(file, "{line}");
    }
}

/// Add a note's start to the file of the notes received.
pub(crate) fn record_received(note: ReceivedNote) {
    append_line(RECEIVED_NOTES, format_args!("{} {}", note.pitch, note.sample));
}

/// Add a plugin loaded, by its name, to the file of the plugins loaded.
pub(crate) fn record_loaded(kind: TestPluginKind) {
    append_line(LOADED_PLUGINS, kind.name());
}

/// The notes' starts that the test synth whose bundle is in a folder has received, in the order it received them; none
/// before it receives one.
pub fn received_notes(folder: &Path) -> Vec<ReceivedNote> {
    let text = fs::read_to_string(folder.join(RECEIVED_NOTES)).unwrap_or_default();
    text.lines().filter_map(read_note).collect()
}

/// How many times the test plugin of a kind whose bundle is in a folder has been loaded.
pub fn load_count(folder: &Path, kind: TestPluginKind) -> usize {
    let text = fs::read_to_string(folder.join(LOADED_PLUGINS)).unwrap_or_default();
    text.lines().filter(|line| *line == kind.name()).count()
}

/// One line of the file: a pitch and a sample, or None for a line not yet written whole.
fn read_note(line: &str) -> Option<ReceivedNote> {
    let (pitch, sample) = line.split_once(' ')?;
    Some(ReceivedNote { pitch: pitch.parse().ok()?, sample: sample.parse().ok()? })
}
