// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of export, each with its key, its command, whose text is its label in the Export dialog, what its file is
//! asked by, and the files it writes.

use llamatron_model::commands::command::Command;
use llamatron_model::file::constants::export_keys as keys;
use llamatron_model::file::exports::ExportOffer;
use llamatron_model::file::file_job::{FileJob, FileKind, FileUse, ListedFiles, MIDI_FILES};
use llamatron_strings::labels::{ExportWord, PageName};
use llamatron_strings::text::files;

use crate::constants::name_templates;

/// A kind of export, in the Export dialog's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportKind {
    Stems,
    Multitrack,
    GeneralMidi,
    Wav,
}

/// What an export of a kind is made from.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ExportSource {
    /// The song's notes, written at once.
    Notes,
    /// The song's sound, which takes time to make: the export shows how far it has got and can be cancelled.
    Sound,
}

/// A kind of export as the table stores it: its key, its command, the job its file or its folder is asked by, the file it
/// writes, by the song's name, or its files' pattern where it writes several, the word the status names it by, and what
/// it is made from.
struct ExportRow {
    key: &'static str,
    command: Command,
    job: &'static FileJob,
    files: &'static str,
    word: &'static str,
    source: ExportSource,
}

/// The WAV files.
static WAV_FILES: FileKind = FileKind {
    name: files::MSG_WAV,
    extensions: &["wav"],
    none_in_folder: files::MSG_NO_WAV_IN_FOLDER,
};

/// The folder the stems are written into.
static STEMS_JOB: FileJob = FileJob {
    accept: files::MSG_EXPORT_HERE_BUTTON,
    ..export_job(files::MSG_EXPORT_STEMS_TITLE, ListedFiles::None)
};

/// The file the multitrack MIDI is written to.
static MULTITRACK_JOB: FileJob =
    export_job(files::MSG_EXPORT_MULTITRACK_TITLE, ListedFiles::OfKind(&MIDI_FILES));

/// The file the General MIDI is written to.
static GENERAL_MIDI_JOB: FileJob =
    export_job(files::MSG_EXPORT_GENERAL_MIDI_TITLE, ListedFiles::OfKind(&MIDI_FILES));

/// The file the sound is written to.
static WAV_JOB: FileJob = export_job(files::MSG_EXPORT_WAV_TITLE, ListedFiles::OfKind(&WAV_FILES));

/// The job of an export by its title and the files it lists.
const fn export_job(title: &'static str, listed: ListedFiles) -> FileJob {
    let (command, accept) = (Command::Export, PageName::EXPORT);
    FileJob { command, title, listed, accept, usage: FileUse::Writes }
}

impl ExportKind {
    /// Every kind, in the Export dialog's order.
    pub const ALL: [ExportKind; 4] =
        [ExportKind::Stems, ExportKind::Multitrack, ExportKind::GeneralMidi, ExportKind::Wav];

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
        let (key, command, job, files, word, source) = match self {
            ExportKind::Stems => (
                keys::STEMS,
                Command::ExportStems,
                &STEMS_JOB,
                name_templates::MIDI_STEM_FILES,
                ExportWord::STEMS,
                ExportSource::Notes,
            ),
            ExportKind::Multitrack => (
                keys::MULTITRACK,
                Command::ExportMultitrack,
                &MULTITRACK_JOB,
                name_templates::MIDI_SONG_FILE,
                ExportWord::MULTITRACK,
                ExportSource::Notes,
            ),
            ExportKind::GeneralMidi => (
                keys::GENERAL_MIDI,
                Command::ExportGeneralMidi,
                &GENERAL_MIDI_JOB,
                name_templates::MIDI_GM_FILE,
                ExportWord::GENERAL_MIDI,
                ExportSource::Notes,
            ),
            ExportKind::Wav => (
                keys::WAV,
                Command::ExportWav,
                &WAV_JOB,
                name_templates::WAV_FILE,
                ExportWord::WAV,
                ExportSource::Sound,
            ),
        };
        ExportRow { key, command, job, files, word, source }
    }

    /// What its file, or the folder of its files, is asked by.
    pub const fn job(self) -> &'static FileJob {
        self.row().job
    }

    /// Whether the kind writes several files, into a folder.
    pub(crate) fn has_several_files(self) -> bool {
        self.job().listed == ListedFiles::None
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
