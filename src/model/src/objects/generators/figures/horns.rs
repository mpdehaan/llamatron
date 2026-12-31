// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The figures for horns and strings.

use llamatron_strings::rhythms::{
    MSG_RHYTHM_INTO_BEAT_3, MSG_RHYTHM_INTO_BEAT_4, MSG_TRAIT_BACKGROUND_RIFF,
    MSG_TRAIT_CALL_AND_RESPONSE,
};

use crate::file::constants::file_format::AccompanimentStyle;
use crate::objects::generators::figures::voices::{
    plain, strike, BAR, DOTTED_QUARTER, EIGHTH, FIFTH_ALONE, FOUR, FOUR_AND, HALF,
    HIGHEST_ROOT_ALONE, HIGH_OCTAVE_ROOTS, HIGH_TRIAD, OCTAVE_ALONE, ONE, ONE_AND, QUARTER,
    ROOT_AND_FIFTH, SIXTEENTH, SIXTH_ALONE, THREE, THREE_AND, TRIAD, TWO, TWO_AND, WHOLE,
};
use crate::objects::generators::figures::{chords, constants, line, texts, StyleFigure};

pub(super) const FIGURES: &[StyleFigure] = &[
    chords(
        AccompanimentStyle::HornsIntoBeat3,
        (constants::HORNS_INTO_BEAT_3, MSG_RHYTHM_INTO_BEAT_3),
        &[strike(TWO_AND, EIGHTH, TRIAD), plain(THREE, QUARTER, TRIAD)],
    ),
    chords(
        AccompanimentStyle::HornsIntoBeat4,
        (constants::HORNS_INTO_BEAT_4, MSG_RHYTHM_INTO_BEAT_4),
        &[strike(THREE_AND, EIGHTH, HIGH_TRIAD), plain(FOUR, QUARTER, HIGH_TRIAD)],
    ),
    chords(
        AccompanimentStyle::BackgroundRiff,
        (constants::BACKGROUND_RIFF, MSG_TRAIT_BACKGROUND_RIFF),
        &[strike(ONE_AND, EIGHTH, TRIAD), plain(TWO, DOTTED_QUARTER, TRIAD)],
    ),
    chords(
        AccompanimentStyle::CallAndResponse,
        (constants::CALL_AND_RESPONSE, MSG_TRAIT_CALL_AND_RESPONSE),
        &[
            plain(THREE, EIGHTH, TRIAD),
            plain(THREE_AND, EIGHTH, TRIAD),
            strike(FOUR, QUARTER, TRIAD),
        ],
    ),
    chords(
        AccompanimentStyle::TwoBarStabs,
        (constants::TWO_BAR_STABS, texts::MSG_TWO_BAR_STABS),
        &[
            strike(ONE, EIGHTH, TRIAD),
            plain(TWO_AND, EIGHTH, TRIAD),
            plain(BAR + TWO_AND, EIGHTH, TRIAD),
            strike(BAR + FOUR_AND, EIGHTH, TRIAD),
        ],
    )
    .over_bars(2),
    line(
        AccompanimentStyle::TwoBarRiff,
        (constants::TWO_BAR_RIFF, texts::MSG_TWO_BAR_RIFF),
        &[
            strike(ONE, QUARTER, FIFTH_ALONE),
            plain(TWO, EIGHTH, SIXTH_ALONE),
            strike(TWO_AND, DOTTED_QUARTER, OCTAVE_ALONE),
            plain(BAR + ONE, QUARTER, SIXTH_ALONE),
            strike(BAR + TWO, HALF, FIFTH_ALONE),
        ],
    )
    .over_bars(2),
    chords(
        AccompanimentStyle::Repeated332,
        (constants::REPEATED_3_3_2, texts::MSG_REPEATED_3_3_2),
        &[
            strike(ONE, SIXTEENTH, TRIAD),
            plain(ONE_AND, SIXTEENTH, TRIAD),
            plain(TWO, SIXTEENTH, TRIAD),
            strike(TWO_AND, SIXTEENTH, TRIAD),
            plain(THREE, SIXTEENTH, TRIAD),
            plain(THREE_AND, SIXTEENTH, TRIAD),
            strike(FOUR, SIXTEENTH, TRIAD),
            plain(FOUR_AND, SIXTEENTH, TRIAD),
        ],
    ),
    line(
        AccompanimentStyle::HighOctaves,
        (constants::HIGH_OCTAVES, texts::MSG_HIGH_OCTAVES),
        &[strike(ONE, WHOLE, HIGH_OCTAVE_ROOTS)],
    ),
    line(
        AccompanimentStyle::HighNote,
        (constants::HIGH_NOTE, texts::MSG_HIGH_NOTE),
        &[strike(ONE, WHOLE, HIGHEST_ROOT_ALONE)],
    ),
    line(
        AccompanimentStyle::RootAndFifth,
        (constants::ROOT_AND_FIFTH, texts::MSG_ROOT_AND_FIFTH),
        &[strike(ONE, WHOLE, ROOT_AND_FIFTH)],
    ),
];
