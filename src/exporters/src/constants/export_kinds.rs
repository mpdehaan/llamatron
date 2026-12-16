// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of export, each with its key and its command, whose text is its label in the Export menu, and the letter a
//! scene takes in a file's name.

use llamatron_model::commands::command::Command;
use llamatron_model::file::exports::ExportOffer;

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

/// A kind of export as the table holds it: its key and its command.
struct ExportRow {
    key: &'static str,
    command: Command,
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
        let (key, command) = match self {
            ExportKind::LiveSet => (keys::LIVE_SET, Command::ExportLiveSet),
            ExportKind::Stems => (keys::STEMS, Command::ExportStems),
            ExportKind::Multitrack => (keys::MULTITRACK, Command::ExportMultitrack),
            ExportKind::Clips => (keys::CLIPS, Command::ExportClips),
            ExportKind::GeneralMidi => (keys::GENERAL_MIDI, Command::ExportGeneralMidi),
            ExportKind::Wav => (keys::WAV, Command::ExportWav),
        };
        ExportRow { key, command }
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
}
