// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The importers' named values.

/// The names the import's choices go by; nothing writes them to a file.
pub(crate) struct ImportChoiceWords;

impl ImportChoiceWords {
    pub(crate) const SONG_NAME: &'static str = "song_name";
    pub(crate) const LONGEST_PATTERN: &'static str = "longest_pattern";
    pub(crate) const UNIQUE_NAMES: &'static str = "unique_names";
    pub(crate) const CHORDS: &'static str = "chords";
    pub(crate) const CONTROLS: &'static str = "controls";
}
