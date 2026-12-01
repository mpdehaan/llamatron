// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The named chord progressions the Chords generator's page offers.

use llamatron_names::file_format;

/// The named progressions in the picker's columns, each by its name with its numerals as written against a major key.
pub static NAMED_PROGRESSIONS: &[&[(&str, &str)]] = &[
    &[
        (file_format::NamedProgression::POP, "I V vi IV"),
        (file_format::NamedProgression::FIFTIES, "I vi IV V"),
        (file_format::NamedProgression::SAD_POP, "vi IV I V"),
        (file_format::NamedProgression::EPIC, "vi IV I V"),
        (file_format::NamedProgression::HOPEFUL, "I IV vi V"),
        (file_format::NamedProgression::ROCK, "I bVII IV"),
        (
            file_format::NamedProgression::MIXOLYDIAN_ROCK,
            "I bVII IV I",
        ),
        (file_format::NamedProgression::POWER_BALLAD, "I V vi iii IV"),
        (file_format::NamedProgression::GRUNGE, "i bVI bIII bVII"),
        (file_format::NamedProgression::PUNK, "I IV V"),
        (file_format::NamedProgression::ROYAL_ROAD, "IV V iii vi"),
        (file_format::NamedProgression::HIP_HOP_LOOP, "i bVI"),
    ],
    &[
        (
            file_format::NamedProgression::TWELVE_BAR_BLUES,
            "I I I I IV IV I I V IV I V",
        ),
        (
            file_format::NamedProgression::QUICK_CHANGE_BLUES,
            "I IV I I IV IV I I V IV I V",
        ),
        (
            file_format::NamedProgression::EIGHT_BAR_BLUES,
            "I V IV IV I V I V",
        ),
        (file_format::NamedProgression::JAZZ_TURNAROUND, "ii V I"),
        (file_format::NamedProgression::LONG_TURNAROUND, "I vi ii V"),
        (file_format::NamedProgression::CIRCLE_OF_FIFTHS, "vi ii V I"),
        (
            file_format::NamedProgression::RHYTHM_CHANGES,
            "I vi ii V I vi ii V",
        ),
        (file_format::NamedProgression::FOLK, "I IV V I"),
        (file_format::NamedProgression::GOSPEL, "I IV I V"),
        (
            file_format::NamedProgression::PACHELBEL,
            "I V vi iii IV I IV V",
        ),
        (file_format::NamedProgression::ANDALUSIAN, "i bVII bVI V"),
        (file_format::NamedProgression::MINOR, "i iv v i"),
    ],
];
