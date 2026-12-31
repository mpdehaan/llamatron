// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a guitar plays on one step of an Accompaniment's bar.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::{labels, marks};

use crate::file::constants::file_format;

/// What a guitar plays on one step of an Accompaniment's bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuitarStroke {
    Nothing,
    Down,
    Up,
    Mute,
    Stab,
    Bass,
    MutedBass,
    AltBass,
    Squeal,
    String1,
    String2,
    String3,
    String4,
    String5,
    String6,
    Sixth,
}

/// The strokes that pluck one string alone, the first string's to the sixth's.
const STRING_STROKES: [GuitarStroke; 6] = [
    GuitarStroke::String1,
    GuitarStroke::String2,
    GuitarStroke::String3,
    GuitarStroke::String4,
    GuitarStroke::String5,
    GuitarStroke::String6,
];

impl ClosedSet for GuitarStroke {
    const ALL: &'static [GuitarStroke] = &[
        GuitarStroke::Nothing,
        GuitarStroke::Down,
        GuitarStroke::Up,
        GuitarStroke::Mute,
        GuitarStroke::Stab,
        GuitarStroke::Bass,
        GuitarStroke::MutedBass,
        GuitarStroke::AltBass,
        GuitarStroke::Squeal,
        GuitarStroke::String1,
        GuitarStroke::String2,
        GuitarStroke::String3,
        GuitarStroke::String4,
        GuitarStroke::String5,
        GuitarStroke::String6,
        GuitarStroke::Sixth,
    ];
    const WORDS: &'static [&'static str] = &[
        file_format::StrokeWords::NOTHING,
        file_format::StrokeWords::DOWN,
        file_format::StrokeWords::UP,
        file_format::TrackWords::MUTE,
        file_format::StrokeWords::STAB,
        file_format::PatternRowWords::BASS,
        file_format::StrokeWords::MUTED_BASS,
        file_format::StrokeWords::ALT_BASS,
        file_format::StrokeWords::SQUEAL,
        file_format::StrokeWords::STRING_1,
        file_format::StrokeWords::STRING_2,
        file_format::StrokeWords::STRING_3,
        file_format::StrokeWords::STRING_4,
        file_format::StrokeWords::STRING_5,
        file_format::StrokeWords::STRING_6,
        file_format::StrokeWords::SIXTH,
    ];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

impl GuitarStroke {
    /// The name a page shows the value by.
    pub fn shown_name(self) -> &'static str {
        match self {
            GuitarStroke::Nothing => labels::MSG_NOTHING_STROKE,
            GuitarStroke::Down => labels::MSG_DOWN_STROKE,
            GuitarStroke::Up => labels::MSG_UP_STROKE,
            GuitarStroke::Mute => labels::MSG_MUTE_STROKE,
            GuitarStroke::Stab => labels::MSG_STAB_STROKE,
            GuitarStroke::Bass => labels::MSG_BASS_STROKE,
            GuitarStroke::MutedBass => labels::MSG_MUTED_BASS_STROKE,
            GuitarStroke::AltBass => labels::MSG_ALT_BASS_STROKE,
            GuitarStroke::Squeal => labels::MSG_SQUEAL_STROKE,
            GuitarStroke::String1 => labels::MSG_STRING_1_STROKE,
            GuitarStroke::String2 => labels::MSG_STRING_2_STROKE,
            GuitarStroke::String3 => labels::MSG_STRING_3_STROKE,
            GuitarStroke::String4 => labels::MSG_STRING_4_STROKE,
            GuitarStroke::String5 => labels::MSG_STRING_5_STROKE,
            GuitarStroke::String6 => labels::MSG_STRING_6_STROKE,
            GuitarStroke::Sixth => labels::MSG_SIXTH_STROKE,
        }
    }

    /// The mark a bar's cell shows the stroke by: a stroke of one string by the string's number.
    pub fn mark(self) -> String {
        let mark = match self {
            GuitarStroke::Nothing => marks::MSG_NOTHING_STROKE_MARK,
            GuitarStroke::Down => marks::MSG_DOWN_STROKE_MARK,
            GuitarStroke::Up => marks::MSG_UP_STROKE_MARK,
            GuitarStroke::Mute => marks::MSG_MUTE_STROKE_MARK,
            GuitarStroke::Stab => marks::MSG_STAB_STROKE_MARK,
            GuitarStroke::Bass => marks::MSG_BASS_STROKE_MARK,
            GuitarStroke::MutedBass => marks::MSG_MUTED_BASS_STROKE_MARK,
            GuitarStroke::AltBass => marks::MSG_ALT_BASS_STROKE_MARK,
            GuitarStroke::Squeal => marks::MSG_SQUEAL_STROKE_MARK,
            GuitarStroke::Sixth => marks::MSG_SIXTH_STROKE_MARK,
            GuitarStroke::String1
            | GuitarStroke::String2
            | GuitarStroke::String3
            | GuitarStroke::String4
            | GuitarStroke::String5
            | GuitarStroke::String6 => {
                return self.string_number().map_or_else(String::new, |number| number.to_string())
            }
        };
        mark.to_string()
    }

    /// The string a stroke plucks alone, counted from the first; none for a stroke of no one string.
    pub fn string_number(self) -> Option<usize> {
        STRING_STROKES.iter().position(|stroke| *stroke == self).map(|place| place + 1)
    }
}
