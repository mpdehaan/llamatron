// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of musician, and what a new musician's settings start as.

use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::{file_format, spec, words};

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
        gives_way: words::SOME,
        notes: "as written",
    },
    MusicianKind {
        instrument: words::BASSIST,
        plays_pitches: true,
        gives_way: file_format::MatrixSource::NONE,
        notes: "as written",
    },
    MusicianKind {
        instrument: words::DRUMMER,
        plays_pitches: false,
        gives_way: file_format::MatrixSource::NONE,
        notes: "as written",
    },
    MusicianKind {
        instrument: "backing piano",
        plays_pitches: true,
        gives_way: words::SOME,
        notes: "as written",
    },
    MusicianKind {
        instrument: "backing organ",
        plays_pitches: true,
        gives_way: words::SOME,
        notes: file_format::ReadyBar::HELD,
    },
    MusicianKind {
        instrument: "backing synth",
        plays_pitches: true,
        gives_way: words::SOME,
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
        gives_way: words::SOME,
        notes: file_format::ReadyBar::HELD,
    },
    MusicianKind {
        instrument: "horn section",
        plays_pitches: true,
        gives_way: words::SOME,
        notes: file_format::Noise::SHORT,
    },
    MusicianKind {
        instrument: "string section",
        plays_pitches: true,
        gives_way: words::SOME,
        notes: file_format::ReadyBar::HELD,
    },
    MusicianKind {
        instrument: words::PERCUSSIONIST,
        plays_pitches: false,
        gives_way: file_format::MatrixSource::NONE,
        notes: "as written",
    },
];

/// What a musician does with a setting left out, and with a section's own setting left out.
pub static MUSICIAN_DEFAULTS: &[(&str, Plain)] = &[
    (
        file_format::TrackSetting::INSTRUMENT,
        Plain::Text("rhythm guitarist"),
    ),
    (words::ACTIVITY, Plain::Text("as written")),
    (words::LOUDNESS, Plain::Whole(0)),
    (words::LOOSENESS, Plain::Whole(0)),
    (
        file_format::GuitarifySetting::ACCENTS,
        Plain::Text(file_format::MatrixSource::NONE),
    ),
    (spec::RANGE, Plain::Text("as written")),
];

pub static MUSICIAN_SECTION_DEFAULTS: &[(&str, Plain)] = &[
    (words::PLAYS, Plain::Flag(true)),
    (words::PLAYED, Plain::Text(words::WHOLE)),
];
