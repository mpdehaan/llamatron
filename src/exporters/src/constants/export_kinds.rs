// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of export, each with its label in the Export menu and the files it writes, and the letter a scene takes in
//! a file's name.

use llamatron_strings::text::labels::ExportLabel;

use crate::constants::name_templates;

/// The letter before a scene's number in a clip's file name.
pub const S: &str = "s";

/// A kind of export, in the Export menu's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportKind {
    LiveSet,
    Stems,
    Multitrack,
    Clips,
    GeneralMidi,
    Wav,
}

/// A kind of export as the table holds it: its label, and the file it writes, by the song's name, or its files' pattern
/// where it writes several.
struct ExportRow {
    label: &'static str,
    files: &'static str,
}

impl ExportKind {
    /// Every kind, in the Export menu's order.
    pub const ALL: [ExportKind; 6] = [
        ExportKind::LiveSet,
        ExportKind::Stems,
        ExportKind::Multitrack,
        ExportKind::Clips,
        ExportKind::GeneralMidi,
        ExportKind::Wav,
    ];

    /// The table: each kind's row.
    const fn row(self) -> ExportRow {
        let (label, files) = match self {
            ExportKind::LiveSet => (ExportLabel::LIVE_SET, name_templates::LIVE_SET_FILE),
            ExportKind::Stems => (ExportLabel::STEMS, name_templates::MIDI_STEM_FILES),
            ExportKind::Multitrack => (ExportLabel::MULTITRACK, name_templates::MIDI_SONG_FILE),
            ExportKind::Clips => (ExportLabel::CLIPS, name_templates::MIDI_CLIP_FILES),
            ExportKind::GeneralMidi => (ExportLabel::GENERAL_MIDI, name_templates::MIDI_GM_FILE),
            ExportKind::Wav => (ExportLabel::WAV, name_templates::WAV_FILE),
        };
        ExportRow { label, files }
    }

    /// The kind as the Export menu names it.
    pub const fn label(self) -> &'static str {
        self.row().label
    }

    /// The file the kind writes, or its files' pattern, as a template filled by the song's name.
    pub const fn files(self) -> &'static str {
        self.row().files
    }
}
