// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sections of a set that hold named items, each knowing the word for one of its items.

use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;

use crate::file::constants::file_format::SetSectionWords;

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

impl ClosedSet for SetSection {
    const ALL: &'static [SetSection] = &[
        SetSection::Scales,
        SetSection::Patterns,
        SetSection::Chains,
        SetSection::Grooves,
        SetSection::Songs,
        SetSection::Tracks,
        SetSection::Draws,
    ];
    const WORDS: &'static [&'static str] = &[
        SetSectionWords::SCALES,
        SetSectionWords::PATTERNS,
        SetSectionWords::CHAINS,
        SetSectionWords::GROOVES,
        SetSectionWords::SONGS,
        SetSectionWords::TRACKS,
        SetSectionWords::DRAWS,
    ];
}

impl SetSection {
    /// The name a page shows the value by.
    pub fn shown_name(self) -> &'static str {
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
