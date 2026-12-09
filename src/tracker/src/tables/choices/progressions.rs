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
            word: file_format::NamedProgression::POP,
            shown: labels::MSG_POP_PROGRESSION,
            numerals: "I V vi IV",
        },
        NamedProgression {
            word: file_format::NamedProgression::FIFTIES,
            shown: labels::MSG_FIFTIES_PROGRESSION,
            numerals: "I vi IV V",
        },
        NamedProgression {
            word: file_format::NamedProgression::SAD_POP,
            shown: labels::MSG_SAD_POP_PROGRESSION,
            numerals: "vi IV I V",
        },
        NamedProgression {
            word: file_format::NamedProgression::EPIC,
            shown: labels::MSG_EPIC_PROGRESSION,
            numerals: "vi IV I V",
        },
        NamedProgression {
            word: file_format::NamedProgression::HOPEFUL,
            shown: labels::MSG_HOPEFUL_PROGRESSION,
            numerals: "I IV vi V",
        },
        NamedProgression {
            word: file_format::NamedProgression::ROCK,
            shown: labels::MSG_ROCK_PROGRESSION,
            numerals: "I bVII IV",
        },
        NamedProgression {
            word: file_format::NamedProgression::MIXOLYDIAN_ROCK,
            shown: labels::MSG_MIXOLYDIAN_ROCK_PROGRESSION,
            numerals: "I bVII IV I",
        },
        NamedProgression {
            word: file_format::NamedProgression::POWER_BALLAD,
            shown: labels::MSG_POWER_BALLAD_PROGRESSION,
            numerals: "I V vi iii IV",
        },
        NamedProgression {
            word: file_format::NamedProgression::GRUNGE,
            shown: labels::MSG_GRUNGE_PROGRESSION,
            numerals: "i bVI bIII bVII",
        },
        NamedProgression {
            word: file_format::NamedProgression::PUNK,
            shown: labels::MSG_PUNK_PROGRESSION,
            numerals: "I IV V",
        },
        NamedProgression {
            word: file_format::NamedProgression::ROYAL_ROAD,
            shown: labels::MSG_ROYAL_ROAD_PROGRESSION,
            numerals: "IV V iii vi",
        },
        NamedProgression {
            word: file_format::NamedProgression::HIP_HOP_LOOP,
            shown: labels::MSG_HIP_HOP_LOOP_PROGRESSION,
            numerals: "i bVI",
        },
    ],
    &[
        NamedProgression {
            word: file_format::NamedProgression::TWELVE_BAR_BLUES,
            shown: labels::MSG_TWELVE_BAR_BLUES_PROGRESSION,
            numerals: "I I I I IV IV I I V IV I V",
        },
        NamedProgression {
            word: file_format::NamedProgression::QUICK_CHANGE_BLUES,
            shown: labels::MSG_QUICK_CHANGE_BLUES_PROGRESSION,
            numerals: "I IV I I IV IV I I V IV I V",
        },
        NamedProgression {
            word: file_format::NamedProgression::EIGHT_BAR_BLUES,
            shown: labels::MSG_EIGHT_BAR_BLUES_PROGRESSION,
            numerals: "I V IV IV I V I V",
        },
        NamedProgression {
            word: file_format::NamedProgression::JAZZ_TURNAROUND,
            shown: labels::MSG_JAZZ_TURNAROUND_PROGRESSION,
            numerals: "ii V I",
        },
        NamedProgression {
            word: file_format::NamedProgression::LONG_TURNAROUND,
            shown: labels::MSG_LONG_TURNAROUND_PROGRESSION,
            numerals: "I vi ii V",
        },
        NamedProgression {
            word: file_format::NamedProgression::CIRCLE_OF_FIFTHS,
            shown: labels::MSG_CIRCLE_OF_FIFTHS_PROGRESSION,
            numerals: "vi ii V I",
        },
        NamedProgression {
            word: file_format::NamedProgression::RHYTHM_CHANGES,
            shown: labels::MSG_RHYTHM_CHANGES_PROGRESSION,
            numerals: "I vi ii V I vi ii V",
        },
        NamedProgression {
            word: file_format::NamedProgression::FOLK,
            shown: labels::MSG_FOLK_PROGRESSION,
            numerals: "I IV V I",
        },
        NamedProgression {
            word: file_format::NamedProgression::GOSPEL,
            shown: labels::MSG_GOSPEL_PROGRESSION,
            numerals: "I IV I V",
        },
        NamedProgression {
            word: file_format::NamedProgression::PACHELBEL,
            shown: labels::MSG_PACHELBEL_PROGRESSION,
            numerals: "I V vi iii IV I IV V",
        },
        NamedProgression {
            word: file_format::NamedProgression::ANDALUSIAN,
            shown: labels::MSG_ANDALUSIAN_PROGRESSION,
            numerals: "i bVII bVI V",
        },
        NamedProgression {
            word: file_format::NamedProgression::MINOR,
            shown: labels::MSG_MINOR_PROGRESSION,
            numerals: "i iv v i",
        },
    ],
];
