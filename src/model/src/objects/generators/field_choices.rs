// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The choices each of a generator's chosen fields offers, in the order its page lists them, and the name a page shows
//! each by: a choice that is one of a closed set of values names itself, and a list of plain choices shows as written.

use llamatron_names::file_format::AccompanimentStyle;

use super::accompaniment::{
    AccompanimentMode, ApproachNote, ChordColoring, GuitarTuning, SingleNoteHandling, StrumOrder,
};
use super::arp::OctaveJump;
use super::chords::{AutoChordKind, ChordsMode};
use super::field::GeneratorField;
use super::phrasing::LineLength;
use crate::objects::named_choice::NamedChoice;
use crate::schema::tables::generator_choices::{
    ACTIVITY_CHOICES, ARP_ORDER_CHOICES, BREATH_CHOICES, DRIFT_PATH_CHOICES, GIVES_WAY_CHOICES,
    GLIDE_AMOUNT_CHOICES, MUSICIAN_ACCENTS_CHOICES, MUSICIAN_NOTES_CHOICES, NOTE_JOIN_CHOICES,
    PLAYER_CHOICES, RANGE_CHOICES, RISE_AND_FALL_CHOICES,
};
use crate::schema::tables::settings::Plain;

/// The words of every value of a closed set, in its order.
fn words_of<T: NamedChoice>() -> Vec<Plain> {
    T::every()
        .iter()
        .map(|value| Plain::Text(value.word()))
        .collect()
}

/// The name a word of a closed set shows by; None for a word no value has.
fn name_of<T: NamedChoice>(word: &str) -> Option<&'static str> {
    T::named(word).map(T::shown_name)
}

impl GeneratorField {
    /// The values the field is chosen from, in its page's order; none for a field that is not chosen from a list.
    pub fn choices(self) -> Vec<Plain> {
        match self {
            GeneratorField::Style => words_of::<AccompanimentStyle>(),
            GeneratorField::StrumDirection => words_of::<StrumOrder>(),
            GeneratorField::Tuning => words_of::<GuitarTuning>(),
            GeneratorField::SingleNotes => words_of::<SingleNoteHandling>(),
            GeneratorField::Color => words_of::<ChordColoring>(),
            GeneratorField::Approach => words_of::<ApproachNote>(),
            GeneratorField::AccompanimentMode => words_of::<AccompanimentMode>(),
            GeneratorField::OctaveJump => words_of::<OctaveJump>(),
            GeneratorField::AutoChord => words_of::<AutoChordKind>(),
            GeneratorField::ChordsMode => words_of::<ChordsMode>(),
            GeneratorField::LineBars => LineLength::ALL
                .iter()
                .map(|length| Plain::Whole(length.bars()))
                .collect(),
            _ => self.listed_choices().to_vec(),
        }
    }

    /// Whether the field's choices show by names of their own, not as the file writes them.
    pub fn has_choice_names(self) -> bool {
        matches!(
            self,
            GeneratorField::Style
                | GeneratorField::StrumDirection
                | GeneratorField::Tuning
                | GeneratorField::SingleNotes
                | GeneratorField::Color
                | GeneratorField::Approach
                | GeneratorField::AccompanimentMode
                | GeneratorField::OctaveJump
                | GeneratorField::AutoChord
                | GeneratorField::ChordsMode
                | GeneratorField::LineBars
        )
    }

    /// The name a choice of the field shows by, by its word in the file; None where it shows as written.
    pub fn choice_name(self, word: &str) -> Option<&'static str> {
        match self {
            GeneratorField::Style => name_of::<AccompanimentStyle>(word),
            GeneratorField::StrumDirection => name_of::<StrumOrder>(word),
            GeneratorField::Tuning => name_of::<GuitarTuning>(word),
            GeneratorField::SingleNotes => name_of::<SingleNoteHandling>(word),
            GeneratorField::Color => name_of::<ChordColoring>(word),
            GeneratorField::Approach => name_of::<ApproachNote>(word),
            GeneratorField::AccompanimentMode => name_of::<AccompanimentMode>(word),
            GeneratorField::OctaveJump => name_of::<OctaveJump>(word),
            GeneratorField::AutoChord => name_of::<AutoChordKind>(word),
            GeneratorField::ChordsMode => name_of::<ChordsMode>(word),
            GeneratorField::LineBars => {
                let bars = word.parse().ok()?;
                LineLength::of_bars(bars).map(LineLength::shown_name)
            }
            _ => None,
        }
    }

    /// The plain choices of a field chosen from a list with no names of its own.
    fn listed_choices(self) -> &'static [Plain] {
        match self {
            GeneratorField::ArpOrder => ARP_ORDER_CHOICES,
            GeneratorField::DriftPath => DRIFT_PATH_CHOICES,
            GeneratorField::Player => PLAYER_CHOICES,
            GeneratorField::Activity => ACTIVITY_CHOICES,
            GeneratorField::GivesWay => GIVES_WAY_CHOICES,
            GeneratorField::MusicianAccents => MUSICIAN_ACCENTS_CHOICES,
            GeneratorField::MusicianNotes => MUSICIAN_NOTES_CHOICES,
            GeneratorField::Range => RANGE_CHOICES,
            GeneratorField::Breath => BREATH_CHOICES,
            GeneratorField::RiseAndFall => RISE_AND_FALL_CHOICES,
            GeneratorField::NoteJoin => NOTE_JOIN_CHOICES,
            GeneratorField::GlideAmount => GLIDE_AMOUNT_CHOICES,
            _ => &[],
        }
    }
}
