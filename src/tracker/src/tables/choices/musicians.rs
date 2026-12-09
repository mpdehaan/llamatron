// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of musician, and what a new musician's settings start as.

use llamatron_model::file::names::file_format;
use llamatron_model::objects::generators::names::generator_names;
use llamatron_parts::names::file_format::MatrixSource;

/// A kind of musician, by the instrument it plays: whether it plays pitches, and how it gives way and holds its notes
/// unless told.
#[derive(Clone, Copy, Debug)]
pub struct MusicianKind {
    pub instrument: &'static str,
    pub plays_pitches: bool,
    pub gives_way: &'static str,
    pub notes: &'static str,
}

/// Each kind of musician, the first the one a musician is where its instrument names none.
pub static MUSICIAN_KINDS: &[MusicianKind] = &[
    MusicianKind {
        instrument: "rhythm guitarist",
        plays_pitches: true,
        gives_way: generator_names::SOME,
        notes: "as written",
    },
    MusicianKind {
        instrument: generator_names::BASSIST,
        plays_pitches: true,
        gives_way: MatrixSource::NONE,
        notes: "as written",
    },
    MusicianKind {
        instrument: generator_names::DRUMMER,
        plays_pitches: false,
        gives_way: MatrixSource::NONE,
        notes: "as written",
    },
    MusicianKind {
        instrument: "backing piano",
        plays_pitches: true,
        gives_way: generator_names::SOME,
        notes: "as written",
    },
    MusicianKind {
        instrument: "backing organ",
        plays_pitches: true,
        gives_way: generator_names::SOME,
        notes: file_format::ReadyBar::HELD,
    },
    MusicianKind {
        instrument: "backing synth",
        plays_pitches: true,
        gives_way: generator_names::SOME,
        notes: file_format::ReadyBar::HELD,
    },
    MusicianKind {
        instrument: "lead guitarist",
        plays_pitches: true,
        gives_way: "plays in the gaps",
        notes: "as written",
    },
    MusicianKind {
        instrument: "lead organ",
        plays_pitches: true,
        gives_way: "plays in the gaps",
        notes: file_format::ReadyBar::HELD,
    },
    MusicianKind {
        instrument: "lead piano",
        plays_pitches: true,
        gives_way: "plays in the gaps",
        notes: "as written",
    },
    MusicianKind {
        instrument: "lead synth",
        plays_pitches: true,
        gives_way: "plays in the gaps",
        notes: "as written",
    },
    MusicianKind {
        instrument: "answering player",
        plays_pitches: true,
        gives_way: "plays in the gaps",
        notes: "as written",
    },
    MusicianKind {
        instrument: "backup singers",
        plays_pitches: true,
        gives_way: generator_names::SOME,
        notes: file_format::ReadyBar::HELD,
    },
    MusicianKind {
        instrument: "horn section",
        plays_pitches: true,
        gives_way: generator_names::SOME,
        notes: generator_names::SHORT,
    },
    MusicianKind {
        instrument: "string section",
        plays_pitches: true,
        gives_way: generator_names::SOME,
        notes: file_format::ReadyBar::HELD,
    },
    MusicianKind {
        instrument: generator_names::PERCUSSIONIST,
        plays_pitches: false,
        gives_way: MatrixSource::NONE,
        notes: "as written",
    },
];
