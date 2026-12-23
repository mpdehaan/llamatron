// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The quality of a triad, and the mark a numeral shows it by.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::marks;

use crate::file::constants::file_format::ChordQualityWords;

/// The quality of a triad: major, minor, diminished or augmented.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChordQuality {
    Major,
    Minor,
    Diminished,
    Augmented,
}

impl ClosedSet for ChordQuality {
    const ALL: &'static [ChordQuality] = &[
        ChordQuality::Major,
        ChordQuality::Minor,
        ChordQuality::Diminished,
        ChordQuality::Augmented,
    ];
    const WORDS: &'static [&'static str] = &[
        ChordQualityWords::MAJOR,
        ChordQualityWords::MINOR,
        ChordQualityWords::DIMINISHED,
        ChordQualityWords::AUGMENTED,
    ];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

impl ChordQuality {
    /// The mark a numeral takes after it: nothing for major and minor, which its case shows.
    pub fn shown_name(self) -> &'static str {
        match self {
            ChordQuality::Major => marks::MSG_MAJOR_QUALITY_MARK,
            ChordQuality::Minor => marks::MSG_MINOR_QUALITY_MARK,
            ChordQuality::Diminished => marks::MSG_DIMINISHED_QUALITY_MARK,
            ChordQuality::Augmented => marks::MSG_AUGMENTED_QUALITY_MARK,
        }
    }
}

/// The mark a numeral of a quality takes after it; nothing for a word no quality has.
pub fn quality_mark(quality: &str) -> &'static str {
    ChordQuality::from_word(quality).map_or("", ChordQuality::shown_name)
}
