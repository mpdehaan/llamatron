// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of export, each with its label in the Export menu and the files it writes, and the letter a scene takes in
//! a file's name.

use llamatron_model::file::exports::ExportOffer;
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

/// The key each kind is found by, as a choice of export names it.
mod keys {
    pub(super) const LIVE_SET: &str = "live_set";
    pub(super) const STEMS: &str = "stems";
    pub(super) const MULTITRACK: &str = "multitrack";
    pub(super) const CLIPS: &str = "clips";
    pub(super) const GENERAL_MIDI: &str = "general_midi";
    pub(super) const WAV: &str = "wav";
}

/// A kind of export as the table holds it: its key, its label, and the file it writes, by the song's name, or its
/// files' pattern where it writes several.
struct ExportRow {
    key: &'static str,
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

    /// Every kind, as Export offers it, in the Export menu's order.
    pub fn offers() -> Vec<ExportOffer> {
        let offers = Self::ALL.map(|kind| ExportOffer { label: kind.label(), key: kind.key() });
        offers.to_vec()
    }

    /// The table: each kind's row.
    const fn row(self) -> ExportRow {
        let (key, label, files) = match self {
            ExportKind::LiveSet => {
                (keys::LIVE_SET, ExportLabel::LIVE_SET, name_templates::LIVE_SET_FILE)
            }
            ExportKind::Stems => (keys::STEMS, ExportLabel::STEMS, name_templates::MIDI_STEM_FILES),
            ExportKind::Multitrack => {
                (keys::MULTITRACK, ExportLabel::MULTITRACK, name_templates::MIDI_SONG_FILE)
            }
            ExportKind::Clips => (keys::CLIPS, ExportLabel::CLIPS, name_templates::MIDI_CLIP_FILES),
            ExportKind::GeneralMidi => {
                (keys::GENERAL_MIDI, ExportLabel::GENERAL_MIDI, name_templates::MIDI_GM_FILE)
            }
            ExportKind::Wav => (keys::WAV, ExportLabel::WAV, name_templates::WAV_FILE),
        };
        ExportRow { key, label, files }
    }

    /// The key the kind is found by.
    pub const fn key(self) -> &'static str {
        self.row().key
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
