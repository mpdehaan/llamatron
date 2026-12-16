// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sections the pattern editor's rows view groups its rows under, each with the word it is known by, its heading
//! and the hint shown while the cursor is in it.

use llamatron_strings::labels;

use crate::constants::row_sections::{
    ADVANCED, BASICS, CHORD_SECTION, DRAW_APPLY, KEYSWITCH_SECTION, MUTE_WHEN, RESTART_WHEN,
    STOP_WHEN,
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
    UseDraws,
    StopWhen,
    RestartWhen,
    MuteWhen,
}

impl RowSection {
    /// Every section, in the order the view lists them.
    pub const ALL: [RowSection; 10] = [
        RowSection::Basics,
        RowSection::Chord,
        RowSection::Timing,
        RowSection::Keyswitch,
        RowSection::Advanced,
        RowSection::Ccs,
        RowSection::UseDraws,
        RowSection::StopWhen,
        RowSection::RestartWhen,
        RowSection::MuteWhen,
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
            RowSection::UseDraws => DRAW_APPLY,
            RowSection::StopWhen => STOP_WHEN,
            RowSection::RestartWhen => RESTART_WHEN,
            RowSection::MuteWhen => MUTE_WHEN,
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
            RowSection::UseDraws => labels::MSG_USE_DRAWS_SECTION_NAME,
            RowSection::StopWhen => labels::MSG_STOP_WHEN_SECTION_NAME,
            RowSection::RestartWhen => labels::MSG_RESTART_WHEN_SECTION_NAME,
            RowSection::MuteWhen => labels::MSG_MUTE_WHEN_SECTION_NAME,
        }
    }

    /// What the section's rows do, shown while the cursor is in it; None for a section that needs no hint.
    pub fn hint(self) -> Option<&'static str> {
        match self {
            RowSection::Advanced => Some(labels::MSG_ADVANCED_SECTION_HINT),
            RowSection::Ccs => Some(labels::MSG_CCS_SECTION_HINT),
            RowSection::UseDraws => Some(labels::MSG_USE_DRAWS_SECTION_HINT),
            RowSection::StopWhen => Some(labels::MSG_STOP_WHEN_SECTION_HINT),
            RowSection::RestartWhen => Some(labels::MSG_RESTART_WHEN_SECTION_HINT),
            RowSection::MuteWhen => Some(labels::MSG_MUTE_WHEN_SECTION_HINT),
            _ => None,
        }
    }

    /// The section a word names; None for a word no section has.
    pub fn named(word: &str) -> Option<RowSection> {
        RowSection::ALL.into_iter().find(|section| section.word() == word)
    }
}
