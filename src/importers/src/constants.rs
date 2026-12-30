// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The importers' named values.

use llamatron_core::editing::tab_name::TabName;
use llamatron_model::commands::command::Command;
use llamatron_model::file::file_job::{FileJob, FileUse, ListedFiles, MIDI_FILES};
use llamatron_strings::importing;
use llamatron_strings::text::files;

/// The MIDI file to import.
pub static IMPORT_MIDI: FileJob = FileJob {
    command: Command::ImportMidi,
    title: files::MSG_IMPORT_MIDI_TITLE,
    listed: ListedFiles::OfKind(&MIDI_FILES),
    accept: importing::MSG_IMPORT_BUTTON,
    usage: FileUse::Reads,
};

/// The one tab the import's choices are placed on.
pub(crate) const IMPORT_TAB: TabName = TabName::new("import", importing::MSG_IMPORT_TITLE);

/// The word of the import's one part, its choices.
pub(crate) const CHOICES_PART: &str = "choices";

/// The names the import's choices go by; nothing writes them to a file.
pub(crate) struct ImportChoiceWords;

impl ImportChoiceWords {
    pub(crate) const SONG_NAME: &'static str = "song_name";
    pub(crate) const LONGEST_PATTERN: &'static str = "longest_pattern";
    pub(crate) const UNIQUE_NAMES: &'static str = "unique_names";
    pub(crate) const CHORDS: &'static str = "chords";
    pub(crate) const CONTROLS: &'static str = "controls";
}
