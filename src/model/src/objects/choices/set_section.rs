// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sections of a set that hold named items, each knowing the word for one of its items.

use llamatron_strings::labels;

use crate::file::constants::file_format::SetSectionWords;
use crate::objects::named_choice::NamedChoice;

/// A section of a set that holds named items: its songs, patterns, tracks, chains, scales, grooves or draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetSection {
    Scales,
    Patterns,
    Chains,
    Grooves,
    Songs,
    Tracks,
    Draws,
}

impl NamedChoice for SetSection {
    fn every() -> &'static [SetSection] {
        &[
            SetSection::Scales,
            SetSection::Patterns,
            SetSection::Chains,
            SetSection::Grooves,
            SetSection::Songs,
            SetSection::Tracks,
            SetSection::Draws,
        ]
    }

    fn word(self) -> &'static str {
        match self {
            SetSection::Scales => SetSectionWords::SCALES,
            SetSection::Patterns => SetSectionWords::PATTERNS,
            SetSection::Chains => SetSectionWords::CHAINS,
            SetSection::Grooves => SetSectionWords::GROOVES,
            SetSection::Songs => SetSectionWords::SONGS,
            SetSection::Tracks => SetSectionWords::TRACKS,
            SetSection::Draws => SetSectionWords::DRAWS,
        }
    }

    fn shown_name(self) -> &'static str {
        match self {
            SetSection::Scales => labels::MSG_SCALES_ITEM_WORD,
            SetSection::Patterns => labels::MSG_PATTERNS_ITEM_WORD,
            SetSection::Chains => labels::MSG_CHAINS_ITEM_WORD,
            SetSection::Grooves => labels::MSG_GROOVES_ITEM_WORD,
            SetSection::Songs => labels::MSG_SONGS_ITEM_WORD,
            SetSection::Tracks => labels::MSG_TRACKS_ITEM_WORD,
            SetSection::Draws => labels::MSG_DRAWS_ITEM_WORD,
        }
    }
}
