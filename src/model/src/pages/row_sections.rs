// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sections the pattern editor's rows view groups its rows under, each with the word it is known by and its
//! heading.

use llamatron_strings::labels;

use crate::constants::row_sections::{
    ADVANCED, BASICS, CHORD_SECTION, DRAW_APPLY, KEYSWITCH_SECTION,
};
use crate::file::constants::file_format::TrackWords;
use crate::objects::generators::constants::generators;

/// A section of the rows view, in the order the view lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RowSection {
    Basics,
    Chord,
    Timing,
    Keyswitch,
    Advanced,
    Ccs,
    Draws,
}

impl RowSection {
    /// Every section, in the order the view lists them.
    pub const ALL: [RowSection; 7] = [
        RowSection::Basics,
        RowSection::Chord,
        RowSection::Timing,
        RowSection::Keyswitch,
        RowSection::Advanced,
        RowSection::Ccs,
        RowSection::Draws,
    ];

    /// The word the view knows the section by, which the open headings remember it by.
    pub fn word(self) -> &'static str {
        match self {
            RowSection::Basics => BASICS,
            RowSection::Chord => CHORD_SECTION,
            RowSection::Timing => generators::TIMING,
            RowSection::Keyswitch => KEYSWITCH_SECTION,
            RowSection::Advanced => ADVANCED,
            RowSection::Ccs => TrackWords::CC,
            RowSection::Draws => DRAW_APPLY,
        }
    }

    /// The section's heading.
    pub fn shown_name(self) -> &'static str {
        match self {
            RowSection::Basics => labels::MSG_BASICS_SECTION_NAME,
            RowSection::Chord => labels::MSG_CHORD_SECTION_NAME,
            RowSection::Timing => labels::MSG_TIMING_SECTION_NAME,
            RowSection::Keyswitch => labels::MSG_KEYSWITCH_SECTION_NAME,
            RowSection::Advanced => labels::MSG_ADVANCED_SECTION_NAME,
            RowSection::Ccs => labels::MSG_CCS_SECTION_NAME,
            RowSection::Draws => labels::MSG_DRAWS_SECTION_NAME,
        }
    }

    /// The section a word names; None for a word no section has.
    pub fn named(word: &str) -> Option<RowSection> {
        RowSection::ALL.into_iter().find(|section| section.word() == word)
    }
}
