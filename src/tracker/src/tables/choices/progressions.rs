// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The named chord progressions the Chords generator's page offers.

use llamatron_model::file::constants::file_format;

use crate::prelude::*;

/// The named progressions in the picker's columns, each by its name with its numerals as written against a major key.
/// A ready-made progression: its word in the file, the name the picker shows and its chords as numerals.
#[derive(Clone, Copy, Debug)]
pub struct NamedProgression {
    pub word: &'static str,
    pub shown: &'static str,
    pub numerals: &'static str,
}

pub static NAMED_PROGRESSIONS: &[&[NamedProgression]] = &[
    &[
        NamedProgression {
            word: file_format::NamedProgressionWords::POP,
            shown: labels::MSG_POP_PROGRESSION,
            numerals: "I V vi IV",
        },
        NamedProgression {
            word: file_format::NamedProgressionWords::FIFTIES,
            shown: labels::MSG_FIFTIES_PROGRESSION,
            numerals: "I vi IV V",
        },
        NamedProgression {
            word: file_format::NamedProgressionWords::SAD_POP,
            shown: labels::MSG_SAD_POP_PROGRESSION,
            numerals: "vi IV I V",
        },
        NamedProgression {
            word: file_format::NamedProgressionWords::EPIC,
            shown: labels::MSG_EPIC_PROGRESSION,
            numerals: "vi IV I V",
        },
        NamedProgression {
            word: file_format::NamedProgressionWords::HOPEFUL,
            shown: labels::MSG_HOPEFUL_PROGRESSION,
            numerals: "I IV vi V",
        },
        NamedProgression {
            word: file_format::NamedProgressionWords::ROCK,
            shown: labels::MSG_ROCK_PROGRESSION,
            numerals: "I bVII IV",
        },
        NamedProgression {
            word: file_format::NamedProgressionWords::MIXOLYDIAN_ROCK,
            shown: labels::MSG_MIXOLYDIAN_ROCK_PROGRESSION,
            numerals: "I bVII IV I",
        },
        NamedProgression {
            word: file_format::NamedProgressionWords::POWER_BALLAD,
            shown: labels::MSG_POWER_BALLAD_PROGRESSION,
            numerals: "I V vi iii IV",
        },
        NamedProgression {
            word: file_format::NamedProgressionWords::GRUNGE,
            shown: labels::MSG_GRUNGE_PROGRESSION,
            numerals: "i bVI bIII bVII",
        },
        NamedProgression {
            word: file_format::NamedProgressionWords::PUNK,
            shown: labels::MSG_PUNK_PROGRESSION,
            numerals: "I IV V",
        },
        NamedProgression {
            word: file_format::NamedProgressionWords::ROYAL_ROAD,
            shown: labels::MSG_ROYAL_ROAD_PROGRESSION,
            numerals: "IV V iii vi",
        },
        NamedProgression {
            word: file_format::NamedProgressionWords::HIP_HOP_LOOP,
            shown: labels::MSG_HIP_HOP_LOOP_PROGRESSION,
            numerals: "i bVI",
        },
    ],
    &[
        NamedProgression {
            word: file_format::NamedProgressionWords::TWELVE_BAR_BLUES,
            shown: labels::MSG_TWELVE_BAR_BLUES_PROGRESSION,
            numerals: "I I I I IV IV I I V IV I V",
        },
        NamedProgression {
            word: file_format::NamedProgressionWords::QUICK_CHANGE_BLUES,
            shown: labels::MSG_QUICK_CHANGE_BLUES_PROGRESSION,
            numerals: "I IV I I IV IV I I V IV I V",
        },
        NamedProgression {
            word: file_format::NamedProgressionWords::EIGHT_BAR_BLUES,
            shown: labels::MSG_EIGHT_BAR_BLUES_PROGRESSION,
            numerals: "I V IV IV I V I V",
        },
        NamedProgression {
            word: file_format::NamedProgressionWords::JAZZ_TURNAROUND,
            shown: labels::MSG_JAZZ_TURNAROUND_PROGRESSION,
            numerals: "ii V I",
        },
        NamedProgression {
            word: file_format::NamedProgressionWords::LONG_TURNAROUND,
            shown: labels::MSG_LONG_TURNAROUND_PROGRESSION,
            numerals: "I vi ii V",
        },
        NamedProgression {
            word: file_format::NamedProgressionWords::CIRCLE_OF_FIFTHS,
            shown: labels::MSG_CIRCLE_OF_FIFTHS_PROGRESSION,
            numerals: "vi ii V I",
        },
        NamedProgression {
            word: file_format::NamedProgressionWords::RHYTHM_CHANGES,
            shown: labels::MSG_RHYTHM_CHANGES_PROGRESSION,
            numerals: "I vi ii V I vi ii V",
        },
        NamedProgression {
            word: file_format::NamedProgressionWords::FOLK,
            shown: labels::MSG_FOLK_PROGRESSION,
            numerals: "I IV V I",
        },
        NamedProgression {
            word: file_format::NamedProgressionWords::GOSPEL,
            shown: labels::MSG_GOSPEL_PROGRESSION,
            numerals: "I IV I V",
        },
        NamedProgression {
            word: file_format::NamedProgressionWords::PACHELBEL,
            shown: labels::MSG_PACHELBEL_PROGRESSION,
            numerals: "I V vi iii IV I IV V",
        },
        NamedProgression {
            word: file_format::NamedProgressionWords::ANDALUSIAN,
            shown: labels::MSG_ANDALUSIAN_PROGRESSION,
            numerals: "i bVII bVI V",
        },
        NamedProgression {
            word: file_format::NamedProgressionWords::MINOR,
            shown: labels::MSG_MINOR_PROGRESSION,
            numerals: "i iv v i",
        },
    ],
];
