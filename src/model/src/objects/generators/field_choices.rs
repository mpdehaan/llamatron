// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The choices each of a generator's chosen fields offers, in the order its page lists them, and the names its page
//! shows them by where they differ from the words in the file.

use super::field::GeneratorField;
use crate::schema::tables::generator_choices::{
    ACCOMPANIMENT_MODE_CHOICES, ACCOMPANIMENT_MODE_NAMES, ACTIVITY_CHOICES, APPROACH_CHOICES,
    APPROACH_NAMES, ARP_ORDER_CHOICES, AUTO_CHORD_CHOICES, AUTO_CHORD_NAMES, BREATH_CHOICES,
    CHORDS_MODE_CHOICES, CHORDS_MODE_NAMES, COLOR_CHOICES, COLOR_NAMES, DRIFT_PATH_CHOICES,
    GIVES_WAY_CHOICES, GLIDE_AMOUNT_CHOICES, LINE_BARS_CHOICES, LINE_BARS_NAMES,
    MUSICIAN_ACCENTS_CHOICES, MUSICIAN_NOTES_CHOICES, NOTE_JOIN_CHOICES, OCTAVE_JUMP_CHOICES,
    OCTAVE_JUMP_NAMES, PLAYER_CHOICES, RANGE_CHOICES, RISE_AND_FALL_CHOICES, SINGLE_NOTES_CHOICES,
    SINGLE_NOTES_NAMES, STRUM_DIRECTION_CHOICES, STRUM_DIRECTION_NAMES, STYLE_NAMES,
    TUNING_CHOICES, TUNING_NAMES,
};
use crate::schema::tables::settings::{Plain, ACCOMPANIMENT_STYLES};

impl GeneratorField {
    /// The values the field is chosen from, in its page's order; none for a field that is not chosen from a list.
    pub fn choices(self) -> &'static [Plain] {
        match self {
            GeneratorField::Style => &ACCOMPANIMENT_STYLES,
            GeneratorField::StrumDirection => STRUM_DIRECTION_CHOICES,
            GeneratorField::Tuning => TUNING_CHOICES,
            GeneratorField::SingleNotes => SINGLE_NOTES_CHOICES,
            GeneratorField::Color => COLOR_CHOICES,
            GeneratorField::Approach => APPROACH_CHOICES,
            GeneratorField::AccompanimentMode => ACCOMPANIMENT_MODE_CHOICES,
            GeneratorField::ArpOrder => ARP_ORDER_CHOICES,
            GeneratorField::OctaveJump => OCTAVE_JUMP_CHOICES,
            GeneratorField::AutoChord => AUTO_CHORD_CHOICES,
            GeneratorField::ChordsMode => CHORDS_MODE_CHOICES,
            GeneratorField::DriftPath => DRIFT_PATH_CHOICES,
            GeneratorField::Player => PLAYER_CHOICES,
            GeneratorField::Activity => ACTIVITY_CHOICES,
            GeneratorField::GivesWay => GIVES_WAY_CHOICES,
            GeneratorField::MusicianAccents => MUSICIAN_ACCENTS_CHOICES,
            GeneratorField::MusicianNotes => MUSICIAN_NOTES_CHOICES,
            GeneratorField::Range => RANGE_CHOICES,
            GeneratorField::LineBars => LINE_BARS_CHOICES,
            GeneratorField::Breath => BREATH_CHOICES,
            GeneratorField::RiseAndFall => RISE_AND_FALL_CHOICES,
            GeneratorField::NoteJoin => NOTE_JOIN_CHOICES,
            GeneratorField::GlideAmount => GLIDE_AMOUNT_CHOICES,
            _ => &[],
        }
    }

    /// The names the field's choices show by; None where they show as the file writes them.
    pub fn choice_names(self) -> Option<&'static [(Plain, &'static str)]> {
        Some(match self {
            GeneratorField::Style => &STYLE_NAMES,
            GeneratorField::StrumDirection => STRUM_DIRECTION_NAMES,
            GeneratorField::Tuning => TUNING_NAMES,
            GeneratorField::SingleNotes => SINGLE_NOTES_NAMES,
            GeneratorField::Color => COLOR_NAMES,
            GeneratorField::Approach => APPROACH_NAMES,
            GeneratorField::AccompanimentMode => ACCOMPANIMENT_MODE_NAMES,
            GeneratorField::OctaveJump => OCTAVE_JUMP_NAMES,
            GeneratorField::AutoChord => AUTO_CHORD_NAMES,
            GeneratorField::ChordsMode => CHORDS_MODE_NAMES,
            GeneratorField::LineBars => LINE_BARS_NAMES,
            _ => return None,
        })
    }
}
