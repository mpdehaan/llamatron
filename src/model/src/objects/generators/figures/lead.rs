// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The figures that answer a tune late in the bar.

use llamatron_strings::rhythms::{
    MSG_TRAIT_END_OF_PHRASE, MSG_TRAIT_FALLING, MSG_TRAIT_RISING, MSG_TRAIT_SHORT_PICKUP,
};

use crate::file::constants::file_format::AccompanimentStyle;
use crate::objects::generators::figures::voices::{
    plain, soft, strike, EIGHTH, FIFTH_ALONE, FOUR, OCTAVE_ALONE, QUARTER, SIXTH_ALONE, THREE,
    THREE_AND,
};
use crate::objects::generators::figures::{constants, line, StyleFigure};

pub(super) const FIGURES: &[StyleFigure] = &[
    line(
        AccompanimentStyle::LeadEndOfPhrase,
        (constants::LEAD_END_OF_PHRASE, MSG_TRAIT_END_OF_PHRASE),
        &[plain(FOUR, QUARTER, OCTAVE_ALONE)],
    ),
    line(
        AccompanimentStyle::LeadRising,
        (constants::LEAD_RISING, MSG_TRAIT_RISING),
        &[plain(THREE, QUARTER, FIFTH_ALONE), strike(FOUR, QUARTER, OCTAVE_ALONE)],
    ),
    line(
        AccompanimentStyle::LeadFalling,
        (constants::LEAD_FALLING, MSG_TRAIT_FALLING),
        &[strike(THREE, QUARTER, OCTAVE_ALONE), plain(FOUR, QUARTER, FIFTH_ALONE)],
    ),
    line(
        AccompanimentStyle::LeadShortPickup,
        (constants::LEAD_SHORT_PICKUP, MSG_TRAIT_SHORT_PICKUP),
        &[
            soft(THREE, EIGHTH, FIFTH_ALONE),
            plain(THREE_AND, EIGHTH, SIXTH_ALONE),
            strike(FOUR, QUARTER, OCTAVE_ALONE),
        ],
    ),
];
