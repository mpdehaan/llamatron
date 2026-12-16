// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of export, each with its command, whose text is its label in the Export menu, and the files it writes, and
//! the letter a scene takes in a file's name.

use llamatron_model::commands::command::Command;
use llamatron_model::file::exports::ExportOffer;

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

/// A kind of export as the table holds it: its key, its command, and the file it writes, by the song's name, or its
/// files' pattern where it writes several.
struct ExportRow {
    key: &'static str,
    command: Command,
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
        let (key, command, files) = match self {
            ExportKind::LiveSet => {
                (keys::LIVE_SET, Command::ExportLiveSet, name_templates::LIVE_SET_FILE)
            }
            ExportKind::Stems => {
                (keys::STEMS, Command::ExportStems, name_templates::MIDI_STEM_FILES)
            }
            ExportKind::Multitrack => {
                (keys::MULTITRACK, Command::ExportMultitrack, name_templates::MIDI_SONG_FILE)
            }
            ExportKind::Clips => {
                (keys::CLIPS, Command::ExportClips, name_templates::MIDI_CLIP_FILES)
            }
            ExportKind::GeneralMidi => {
                (keys::GENERAL_MIDI, Command::ExportGeneralMidi, name_templates::MIDI_GM_FILE)
            }
            ExportKind::Wav => (keys::WAV, Command::ExportWav, name_templates::WAV_FILE),
        };
        ExportRow { key, command, files }
    }

    /// The key the kind is found by.
    pub const fn key(self) -> &'static str {
        self.row().key
    }

    /// The command that exports the kind.
    pub const fn command(self) -> Command {
        self.row().command
    }

    /// The kind as the Export menu names it: its command's text.
    pub fn label(self) -> &'static str {
        self.command().definition().map_or_else(Default::default, |definition| definition.text)
    }

    /// The file the kind writes, or its files' pattern, as a template filled by the song's name.
    pub const fn files(self) -> &'static str {
        self.row().files
    }
}
