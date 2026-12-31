// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sections of a set that hold named items, each knowing the word for one of its items.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;

use crate::file::constants::file_format::SetSectionWords;
use crate::objects::groove::choice::groove_label;
use crate::objects::naming::CopyMark;

/// A section of a set that holds named items: its songs, patterns, tracks, scales, grooves or draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetSection {
    Scales,
    Patterns,
    Grooves,
    Songs,
    Tracks,
    Draws,
}

impl ClosedSet for SetSection {
    const ALL: &'static [SetSection] = &[
        SetSection::Scales,
        SetSection::Patterns,
        SetSection::Grooves,
        SetSection::Songs,
        SetSection::Tracks,
        SetSection::Draws,
    ];
    const WORDS: &'static [&'static str] = &[
        SetSectionWords::SCALES,
        SetSectionWords::PATTERNS,
        SetSectionWords::GROOVES,
        SetSectionWords::SONGS,
        SetSectionWords::TRACKS,
        SetSectionWords::DRAWS,
    ];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

impl SetSection {
    /// The name a page shows the value by.
    pub fn shown_name(self) -> &'static str {
        match self {
            SetSection::Scales => labels::MSG_SCALES_ITEM_WORD,
            SetSection::Patterns => labels::MSG_PATTERNS_ITEM_WORD,
            SetSection::Grooves => labels::MSG_GROOVES_ITEM_WORD,
            SetSection::Songs => labels::MSG_SONGS_ITEM_WORD,
            SetSection::Tracks => labels::MSG_TRACKS_ITEM_WORD,
            SetSection::Draws => labels::MSG_DRAWS_ITEM_WORD,
        }
    }

    /// How a copy of one of the section's items is named: in parentheses for a groove, whose factory names end in a
    /// number that means its timing, as 8th swing 58 (2); by the number a name ends in counted up for the rest, as
    /// verse-2 for verse and verse-3 for verse-2.
    pub fn copy_mark(self) -> CopyMark {
        match self {
            SetSection::Grooves => CopyMark::Parentheses,
            SetSection::Scales
            | SetSection::Patterns
            | SetSection::Songs
            | SetSection::Tracks
            | SetSection::Draws => CopyMark::TrailingNumber,
        }
    }

    /// How a copy of an item of the section a word names is named; by the number a name ends in for a section that is none of these.
    pub fn copy_mark_of(section: &str) -> CopyMark {
        SetSection::from_word(section).map_or_else(CopyMark::default, SetSection::copy_mark)
    }

    /// The name that a person reads for an item of the section that a word names.
    pub fn item_label<'a>(section: &str, name: &'a str) -> &'a str {
        match SetSection::from_word(section) {
            Some(SetSection::Grooves) => groove_label(name),
            _ => name,
        }
    }
}
