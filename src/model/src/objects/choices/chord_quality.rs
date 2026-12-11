// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The quality of a triad, and the mark a numeral shows it by.

use llamatron_strings::marks;

use crate::file::constants::file_format::ChordQualityWords;
use crate::objects::named_choice::NamedChoice;

/// The quality of a triad: major, minor, diminished or augmented.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChordQuality {
    Major,
    Minor,
    Diminished,
    Augmented,
}

impl NamedChoice for ChordQuality {
    fn every() -> &'static [ChordQuality] {
        &[
            ChordQuality::Major,
            ChordQuality::Minor,
            ChordQuality::Diminished,
            ChordQuality::Augmented,
        ]
    }

    fn word(self) -> &'static str {
        match self {
            ChordQuality::Major => ChordQualityWords::MAJOR,
            ChordQuality::Minor => ChordQualityWords::MINOR,
            ChordQuality::Diminished => ChordQualityWords::DIMINISHED,
            ChordQuality::Augmented => ChordQualityWords::AUGMENTED,
        }
    }

    /// The mark a numeral takes after it: nothing for major and minor, which its case shows.
    fn shown_name(self) -> &'static str {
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
    ChordQuality::named(quality).map_or("", ChordQuality::shown_name)
}
