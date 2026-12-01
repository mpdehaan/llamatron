// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of musician, and what a new musician's settings start as.

use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::{file_format, spec, words};

/// Each kind of musician: whether it plays pitches, and how it gives way and holds its notes unless told.
pub static MUSICIAN_KINDS: &[(&str, bool, &str, &str)] = &[
    ("rhythm guitarist", true, words::SOME, "as written"),
    (
        words::BASSIST,
        true,
        file_format::MatrixSource::NONE,
        "as written",
    ),
    (
        words::DRUMMER,
        false,
        file_format::MatrixSource::NONE,
        "as written",
    ),
    ("backing piano", true, words::SOME, "as written"),
    (
        "backing organ",
        true,
        words::SOME,
        file_format::ReadyBar::HELD,
    ),
    (
        "backing synth",
        true,
        words::SOME,
        file_format::ReadyBar::HELD,
    ),
    ("lead guitarist", true, "plays in the gaps", "as written"),
    (
        "lead organ",
        true,
        "plays in the gaps",
        file_format::ReadyBar::HELD,
    ),
    ("lead piano", true, "plays in the gaps", "as written"),
    ("lead synth", true, "plays in the gaps", "as written"),
    ("answering player", true, "plays in the gaps", "as written"),
    (
        "backup singers",
        true,
        words::SOME,
        file_format::ReadyBar::HELD,
    ),
    ("horn section", true, words::SOME, file_format::Noise::SHORT),
    (
        "string section",
        true,
        words::SOME,
        file_format::ReadyBar::HELD,
    ),
    (
        words::PERCUSSIONIST,
        false,
        file_format::MatrixSource::NONE,
        "as written",
    ),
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
