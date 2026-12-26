// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of export, each with its key, its command, whose text is its label in the Export dialog, and the files it
//! writes, and the letter a scene takes in a file's name.

use llamatron_model::commands::command::Command;
use llamatron_model::file::constants::export_keys as keys;
use llamatron_model::file::exports::ExportOffer;
use llamatron_strings::labels::ExportWord;

use crate::constants::name_templates;

/// The letter before a scene's number in a clip's file name.
pub const S: &str = "s";

/// A kind of export, in the Export dialog's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportKind {
    LiveSet,
    Stems,
    Multitrack,
    Clips,
    GeneralMidi,
    Wav,
}

/// Whether a person is asked before an export of a kind is written over an earlier one.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Overwriting {
    /// Asked, since a person works in the file after it is exported.
    Asks,
    Unasked,
}

/// What an export of a kind is made from.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ExportSource {
    /// The song's notes, written at once.
    Notes,
    /// The song's sound, which takes time to make: the export shows how far it has got and can be cancelled.
    Sound,
}

/// A kind of export as the table stores it: its key, its command, the file it writes, by the song's name, or its files'
/// pattern where it writes several, the word the status names it by, whether writing over one asks first, and what it is
/// made from.
struct ExportRow {
    key: &'static str,
    command: Command,
    files: &'static str,
    word: &'static str,
    overwriting: Overwriting,
    source: ExportSource,
}

impl ExportKind {
    /// Every kind, in the Export dialog's order.
    pub const ALL: [ExportKind; 6] = [
        ExportKind::LiveSet,
        ExportKind::Stems,
        ExportKind::Multitrack,
        ExportKind::Clips,
        ExportKind::GeneralMidi,
        ExportKind::Wav,
    ];

    /// Every kind, as Export offers it, in the Export dialog's order.
    pub fn offers() -> Vec<ExportOffer> {
        let offers = Self::ALL.map(|kind| ExportOffer { label: kind.label(), key: kind.key() });
        offers.to_vec()
    }

    /// The kind a key finds; none for a key of no kind.
    pub fn of_key(key: &str) -> Option<ExportKind> {
        Self::ALL.into_iter().find(|kind| kind.key() == key)
    }

    /// The table: each kind's row.
    const fn row(self) -> ExportRow {
        let (key, command, files, word, overwriting, source) = match self {
            ExportKind::LiveSet => (
                keys::LIVE_SET,
                Command::ExportLiveSet,
                name_templates::LIVE_SET_FILE,
                ExportWord::LIVE_SET,
                Overwriting::Asks,
                ExportSource::Notes,
            ),
            ExportKind::Stems => (
                keys::STEMS,
                Command::ExportStems,
                name_templates::MIDI_STEM_FILES,
                ExportWord::STEMS,
                Overwriting::Unasked,
                ExportSource::Notes,
            ),
            ExportKind::Multitrack => (
                keys::MULTITRACK,
                Command::ExportMultitrack,
                name_templates::MIDI_SONG_FILE,
                ExportWord::MULTITRACK,
                Overwriting::Unasked,
                ExportSource::Notes,
            ),
            ExportKind::Clips => (
                keys::CLIPS,
                Command::ExportClips,
                name_templates::MIDI_CLIP_FILES,
                ExportWord::CLIPS,
                Overwriting::Unasked,
                ExportSource::Notes,
            ),
            ExportKind::GeneralMidi => (
                keys::GENERAL_MIDI,
                Command::ExportGeneralMidi,
                name_templates::MIDI_GM_FILE,
                ExportWord::GENERAL_MIDI,
                Overwriting::Unasked,
                ExportSource::Notes,
            ),
            ExportKind::Wav => (
                keys::WAV,
                Command::ExportWav,
                name_templates::WAV_FILE,
                ExportWord::WAV,
                Overwriting::Unasked,
                ExportSource::Sound,
            ),
        };
        ExportRow { key, command, files, word, overwriting, source }
    }

    /// The word the status names the kind by, after an export of it.
    pub const fn word(self) -> &'static str {
        self.row().word
    }

    /// The key the kind is found by.
    pub const fn key(self) -> &'static str {
        self.row().key
    }

    /// The command that exports the kind.
    pub const fn command(self) -> Command {
        self.row().command
    }

    /// Whether a person is asked before an export of the kind is written over an earlier one (3691 A).
    pub fn asks_before_overwriting(self) -> bool {
        self.row().overwriting == Overwriting::Asks
    }

    /// Whether the kind is a file of sound, made by playing the song, so that it takes time, shows how far it has got and
    /// can be cancelled.
    pub fn is_sound(self) -> bool {
        self.row().source == ExportSource::Sound
    }

    /// The kind as the Export dialog names it: its command's text.
    pub fn label(self) -> &'static str {
        self.command().definition().map_or_else(Default::default, |definition| definition.text)
    }

    /// The file the kind writes, or its files' pattern, as a template filled by the export's name.
    pub(crate) const fn files(self) -> &'static str {
        self.row().files
    }
}
