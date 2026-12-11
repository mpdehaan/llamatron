// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a guitar plays on one step of an Accompaniment's bar.

use llamatron_strings::{labels, marks};

use crate::file::constants::file_format;
use crate::objects::named_choice::NamedChoice;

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
}

impl NamedChoice for GuitarStroke {
    fn every() -> &'static [GuitarStroke] {
        &[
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
        ]
    }

    fn word(self) -> &'static str {
        match self {
            GuitarStroke::Nothing => file_format::StrokeWords::NOTHING,
            GuitarStroke::Down => file_format::StrokeWords::DOWN,
            GuitarStroke::Up => file_format::StrokeWords::UP,
            GuitarStroke::Mute => file_format::TrackWords::MUTE,
            GuitarStroke::Stab => file_format::StrokeWords::STAB,
            GuitarStroke::Bass => file_format::PatternRowWords::BASS,
            GuitarStroke::MutedBass => file_format::StrokeWords::MUTED_BASS,
            GuitarStroke::AltBass => file_format::StrokeWords::ALT_BASS,
            GuitarStroke::Squeal => file_format::StrokeWords::SQUEAL,
            GuitarStroke::String1 => file_format::StrokeWords::STRING_1,
            GuitarStroke::String2 => file_format::StrokeWords::STRING_2,
            GuitarStroke::String3 => file_format::StrokeWords::STRING_3,
            GuitarStroke::String4 => file_format::StrokeWords::STRING_4,
        }
    }

    fn shown_name(self) -> &'static str {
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
        }
    }
}

impl GuitarStroke {
    /// The mark a bar's cell shows the stroke by.
    pub fn mark(self) -> &'static str {
        match self {
            GuitarStroke::Nothing => marks::MSG_NOTHING_STROKE_MARK,
            GuitarStroke::Down => marks::MSG_DOWN_STROKE_MARK,
            GuitarStroke::Up => marks::MSG_UP_STROKE_MARK,
            GuitarStroke::Mute => marks::MSG_MUTE_STROKE_MARK,
            GuitarStroke::Stab => marks::MSG_STAB_STROKE_MARK,
            GuitarStroke::Bass => marks::MSG_BASS_STROKE_MARK,
            GuitarStroke::MutedBass => marks::MSG_MUTED_BASS_STROKE_MARK,
            GuitarStroke::AltBass => marks::MSG_ALT_BASS_STROKE_MARK,
            GuitarStroke::Squeal => marks::MSG_SQUEAL_STROKE_MARK,
            GuitarStroke::String1 => marks::MSG_STRING_1_STROKE_MARK,
            GuitarStroke::String2 => marks::MSG_STRING_2_STROKE_MARK,
            GuitarStroke::String3 => marks::MSG_STRING_3_STROKE_MARK,
            GuitarStroke::String4 => marks::MSG_STRING_4_STROKE_MARK,
        }
    }
}
