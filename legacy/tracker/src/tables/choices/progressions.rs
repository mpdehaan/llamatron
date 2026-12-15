// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The named chord progressions the Chords generator's page offers.

use crate::prelude::*;

/// The named progressions in the picker's columns, each by its name with its numerals as written against a major key.
/// A ready-made progression: its word in the file, the name the picker shows and its chords as numerals.
#[derive(Clone, Copy, Debug)]
pub(crate) struct NamedProgression {
    pub(crate) shown: &'static str,
    pub(crate) numerals: &'static str,
}

pub(crate) static NAMED_PROGRESSIONS: &[&[NamedProgression]] = &[
    &[
        NamedProgression { shown: labels::MSG_POP_PROGRESSION, numerals: "I V vi IV" },
        NamedProgression { shown: labels::MSG_FIFTIES_PROGRESSION, numerals: "I vi IV V" },
        NamedProgression { shown: labels::MSG_SAD_POP_PROGRESSION, numerals: "vi IV I V" },
        NamedProgression { shown: labels::MSG_EPIC_PROGRESSION, numerals: "vi IV I V" },
        NamedProgression { shown: labels::MSG_HOPEFUL_PROGRESSION, numerals: "I IV vi V" },
        NamedProgression { shown: labels::MSG_ROCK_PROGRESSION, numerals: "I bVII IV" },
        NamedProgression {
            shown: labels::MSG_MIXOLYDIAN_ROCK_PROGRESSION,
            numerals: "I bVII IV I",
        },
        NamedProgression { shown: labels::MSG_POWER_BALLAD_PROGRESSION, numerals: "I V vi iii IV" },
        NamedProgression { shown: labels::MSG_GRUNGE_PROGRESSION, numerals: "i bVI bIII bVII" },
        NamedProgression { shown: labels::MSG_PUNK_PROGRESSION, numerals: "I IV V" },
        NamedProgression { shown: labels::MSG_ROYAL_ROAD_PROGRESSION, numerals: "IV V iii vi" },
        NamedProgression { shown: labels::MSG_HIP_HOP_LOOP_PROGRESSION, numerals: "i bVI" },
    ],
    &[
        NamedProgression {
            shown: labels::MSG_TWELVE_BAR_BLUES_PROGRESSION,
            numerals: "I I I I IV IV I I V IV I V",
        },
        NamedProgression {
            shown: labels::MSG_QUICK_CHANGE_BLUES_PROGRESSION,
            numerals: "I IV I I IV IV I I V IV I V",
        },
        NamedProgression {
            shown: labels::MSG_EIGHT_BAR_BLUES_PROGRESSION,
            numerals: "I V IV IV I V I V",
        },
        NamedProgression { shown: labels::MSG_JAZZ_TURNAROUND_PROGRESSION, numerals: "ii V I" },
        NamedProgression { shown: labels::MSG_LONG_TURNAROUND_PROGRESSION, numerals: "I vi ii V" },
        NamedProgression { shown: labels::MSG_CIRCLE_OF_FIFTHS_PROGRESSION, numerals: "vi ii V I" },
        NamedProgression {
            shown: labels::MSG_RHYTHM_CHANGES_PROGRESSION,
            numerals: "I vi ii V I vi ii V",
        },
        NamedProgression { shown: labels::MSG_FOLK_PROGRESSION, numerals: "I IV V I" },
        NamedProgression { shown: labels::MSG_GOSPEL_PROGRESSION, numerals: "I IV I V" },
        NamedProgression {
            shown: labels::MSG_PACHELBEL_PROGRESSION,
            numerals: "I V vi iii IV I IV V",
        },
        NamedProgression { shown: labels::MSG_ANDALUSIAN_PROGRESSION, numerals: "i bVII bVI V" },
        NamedProgression { shown: labels::MSG_MINOR_PROGRESSION, numerals: "i iv v i" },
    ],
];
