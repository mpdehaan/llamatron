// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The rows a pattern has: how each keeps and writes its steps, and what the pattern editor says of each.

use llamatron_names::{file_format, midi};
use llamatron_strings::labels;

use crate::schema::tables::settings::Plain;
use crate::schema::tables::{defaults, limits};

/// How a pattern keeps and writes a row's steps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RowKind {
    Plain,
    Toggle,
    ChosenSet(&'static [Plain]),
}

/// A row of a pattern: how the pattern keeps and writes its steps, and what the pattern editor says of it, its lowest
/// and highest number, its default, whether a blank step is quiet, its choices, what a blank step holds, whether drum
/// patterns have it, and the longest length it holds.
#[derive(Debug, PartialEq)]
pub struct RowDescription {
    pub name: &'static str,
    /// The row's label on the pattern editor's pages.
    pub label: &'static str,
    pub kind: RowKind,
    /// Whether a rest still holds the row's value, which erasing a step's note leaves.
    pub held_by_rest: bool,
    pub lowest: Option<i64>,
    pub highest: Option<i64>,
    pub default: Option<Plain>,
    pub quiet: bool,
    pub choices: &'static [Plain],
    pub blank: Plain,
    pub in_drum_patterns: bool,
    pub most: Option<i64>,
    /// Whether a value on the row reads a draw: a draw's note, velocity or reset, or a statement.
    pub reads_draws: bool,
}

impl RowDescription {
    /// A row as most are: kept as it is written, part of a step's note, meaning the same on drums, any value, nothing chosen from, a blank step holding nothing and sounding as the row before
    /// it does, in drum patterns too, reading no Draw. A row's description names only what differs.
    pub const fn plain(name: &'static str, label: &'static str) -> RowDescription {
        RowDescription {
            name,
            label,
            kind: RowKind::Plain,
            held_by_rest: false,
            lowest: None,
            highest: None,
            default: None,
            quiet: false,
            choices: &[],
            blank: Plain::Null,
            in_drum_patterns: true,
            most: None,
            reads_draws: false,
        }
    }
}

pub static ROW_DESCRIPTIONS: &[RowDescription] = &[
    RowDescription {
        lowest: Some(limits::MIN_DEGREE),
        ..RowDescription::plain(
            file_format::Row::DEGREE,
            labels::MSG_DEGREE_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        most: Some(limits::MAX_GATE),
        ..RowDescription::plain(file_format::Row::GATE, labels::MSG_GATE_PATTERN_ROW_LABEL)
    },
    RowDescription {
        choices: &[
            Plain::Text(file_format::GateModifier::DOTTED),
            Plain::Text(file_format::GateModifier::TRIPLET),
        ],
        ..RowDescription::plain(file_format::Row::DOT, labels::MSG_DOT_PATTERN_ROW_LABEL)
    },
    RowDescription {
        choices: &[
            Plain::Text(file_format::Accidental::SHARP),
            Plain::Text(file_format::Accidental::FLAT),
        ],
        ..RowDescription::plain(
            file_format::Row::ACCIDENTAL,
            labels::MSG_ACCIDENTAL_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        lowest: Some(limits::MIN_OCTAVE),
        highest: Some(limits::MAX_OCTAVE),
        ..RowDescription::plain(
            file_format::Row::OCTAVE,
            labels::MSG_OCTAVE_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[
            Plain::Text(file_format::ChordSymbol::MAJOR),
            Plain::Text(file_format::ChordSymbol::MINOR),
            Plain::Text(file_format::ChordSymbol::SUS2),
            Plain::Text(file_format::ChordSymbol::SUS4),
            Plain::Text(file_format::ChordSymbol::DIMINISHED),
            Plain::Text(file_format::ChordSymbol::AUGMENTED),
            Plain::Text(file_format::ChordSymbol::POWER),
            Plain::Text(file_format::ChordSymbol::MAJOR6),
            Plain::Text(file_format::ChordSymbol::MINOR6),
            Plain::Text(file_format::ChordSymbol::DOMINANT7),
            Plain::Text(file_format::ChordSymbol::MAJOR7),
            Plain::Text(file_format::ChordSymbol::MINOR7),
            Plain::Text(file_format::ChordSymbol::MINOR_MAJOR7),
            Plain::Text(file_format::ChordSymbol::DIMINISHED7),
            Plain::Text(file_format::ChordSymbol::HALF_DIMINISHED7),
            Plain::Text(file_format::ChordSymbol::AUGMENTED7),
            Plain::Text(file_format::ChordSymbol::AUGMENTED_MAJOR7),
            Plain::Text(file_format::ChordSymbol::DOMINANT7_SUS4),
            Plain::Text(file_format::ChordSymbol::ADD9),
            Plain::Text(file_format::ChordSymbol::MINOR_ADD9),
            Plain::Text(file_format::ChordSymbol::DOMINANT9),
            Plain::Text(file_format::ChordSymbol::MAJOR9),
            Plain::Text(file_format::ChordSymbol::MINOR9),
            Plain::Text(file_format::ChordSymbol::DOMINANT11),
            Plain::Text(file_format::ChordSymbol::MAJOR11),
            Plain::Text(file_format::ChordSymbol::MINOR11),
            Plain::Text(file_format::ChordSymbol::DOMINANT13),
            Plain::Text(file_format::ChordSymbol::MAJOR13),
            Plain::Text(file_format::ChordSymbol::MINOR13),
            Plain::Text(file_format::ChordSymbol::SCALE_FIFTH),
            Plain::Text(file_format::ChordSymbol::SCALE_TRIAD),
            Plain::Text(file_format::ChordSymbol::SCALE_SEVENTH),
            Plain::Text(file_format::ChordSymbol::SCALE_NINTH),
            Plain::Text(file_format::ChordSymbol::SCALE_ELEVENTH),
            Plain::Text(file_format::ChordSymbol::SCALE_THIRTEENTH),
            Plain::Text(file_format::ChordSymbol::OCTAVE),
            Plain::Text(file_format::ChordSymbol::MINOR_THIRD),
            Plain::Text(file_format::ChordSymbol::MAJOR_THIRD),
            Plain::Text(file_format::ChordSymbol::FOURTH),
            Plain::Text(file_format::ChordSymbol::MINOR_SIXTH),
            Plain::Text(file_format::ChordSymbol::MAJOR_SIXTH),
        ],
        in_drum_patterns: false,
        ..RowDescription::plain(file_format::Row::CHORD, labels::MSG_CHORD_PATTERN_ROW_LABEL)
    },
    RowDescription {
        choices: &[Plain::Whole(1), Plain::Whole(2), Plain::Whole(3)],
        in_drum_patterns: false,
        ..RowDescription::plain(
            file_format::Row::INVERSION,
            labels::MSG_INVERSION_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[
            Plain::Text(file_format::Doubling::LOW_UP),
            Plain::Text(file_format::Doubling::ALL_UP),
            Plain::Text(file_format::Doubling::ALL_DOWN),
            Plain::Text(file_format::Doubling::TOP_DOWN),
        ],
        in_drum_patterns: false,
        ..RowDescription::plain(
            file_format::Row::DOUBLE,
            labels::MSG_DOUBLE_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[
            Plain::Text(file_format::Omission::NO_THIRD),
            Plain::Text(file_format::Omission::NO_FIFTH),
            Plain::Text(file_format::Omission::NO_ROOT),
            Plain::Text(file_format::Omission::NO_THIRD_FIFTH),
            Plain::Text(file_format::Omission::NO_ROOT_FIFTH),
        ],
        in_drum_patterns: false,
        ..RowDescription::plain(file_format::Row::OMIT, labels::MSG_OMIT_PATTERN_ROW_LABEL)
    },
    RowDescription {
        choices: &[
            Plain::Text(file_format::BassNote::FLAT_SECOND),
            Plain::Text(file_format::BassNote::SECOND),
            Plain::Text(file_format::BassNote::SHARP_SECOND),
            Plain::Text(file_format::BassNote::FLAT_THIRD),
            Plain::Text(file_format::BassNote::THIRD),
            Plain::Text(file_format::BassNote::SHARP_THIRD),
            Plain::Text(file_format::BassNote::FLAT_FOURTH),
            Plain::Text(file_format::BassNote::FOURTH),
            Plain::Text(file_format::BassNote::SHARP_FOURTH),
            Plain::Text(file_format::BassNote::FLAT_FIFTH),
            Plain::Text(file_format::BassNote::FIFTH),
            Plain::Text(file_format::BassNote::SHARP_FIFTH),
            Plain::Text(file_format::BassNote::FLAT_SIXTH),
            Plain::Text(file_format::BassNote::SIXTH),
            Plain::Text(file_format::BassNote::SHARP_SIXTH),
            Plain::Text(file_format::BassNote::FLAT_SEVENTH),
            Plain::Text(file_format::BassNote::SEVENTH),
            Plain::Text(file_format::BassNote::SHARP_SEVENTH),
        ],
        in_drum_patterns: false,
        ..RowDescription::plain(file_format::Row::BASS, labels::MSG_BASS_PATTERN_ROW_LABEL)
    },
    RowDescription {
        blank: Plain::Flag(false),
        in_drum_patterns: false,
        kind: RowKind::Toggle,
        ..RowDescription::plain(
            file_format::Row::BASS_OCTAVE,
            labels::MSG_BASS_OCTAVE_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[
            Plain::Text(file_format::Tension::FLAT_NINTH),
            Plain::Text(file_format::Tension::NINTH),
            Plain::Text(file_format::Tension::SHARP_NINTH),
            Plain::Text(file_format::Tension::ELEVENTH),
            Plain::Text(file_format::Tension::SHARP_ELEVENTH),
            Plain::Text(file_format::Tension::FLAT_THIRTEENTH),
            Plain::Text(file_format::Tension::THIRTEENTH),
        ],
        in_drum_patterns: false,
        kind: RowKind::ChosenSet(&[
            Plain::Text(file_format::Tension::FLAT_NINTH),
            Plain::Text(file_format::Tension::NINTH),
            Plain::Text(file_format::Tension::SHARP_NINTH),
            Plain::Text(file_format::Tension::ELEVENTH),
            Plain::Text(file_format::Tension::SHARP_ELEVENTH),
            Plain::Text(file_format::Tension::FLAT_THIRTEENTH),
            Plain::Text(file_format::Tension::THIRTEENTH),
        ]),
        ..RowDescription::plain(
            file_format::Row::TENSION,
            labels::MSG_TENSION_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[
            Plain::Text(file_format::ScaleKind::AEOLIAN),
            Plain::Text(file_format::ScaleKind::ALTERED),
            Plain::Text(file_format::ScaleKind::AUGMENTED),
            Plain::Text(file_format::ScaleKind::BEBOP_DOMINANT),
            Plain::Text(file_format::ScaleKind::BEBOP_MAJOR),
            Plain::Text(file_format::ScaleKind::BLUES),
            Plain::Text(file_format::ScaleKind::CHROMATIC),
            Plain::Text(file_format::ScaleKind::DORIAN),
            Plain::Text(file_format::ScaleKind::DORIAN_FLAT2),
            Plain::Text(file_format::ScaleKind::DOUBLE_HARMONIC),
            Plain::Text(file_format::ScaleKind::EGYPTIAN),
            Plain::Text(file_format::ScaleKind::ENIGMATIC),
            Plain::Text(file_format::ScaleKind::HALF_WHOLE_DIMINISHED),
            Plain::Text(file_format::ScaleKind::HARMONIC_MAJOR),
            Plain::Text(file_format::ScaleKind::HARMONIC_MINOR),
            Plain::Text(file_format::ScaleKind::HIRAJOSHI),
            Plain::Text(file_format::ScaleKind::HUNGARIAN_MAJOR),
            Plain::Text(file_format::ScaleKind::HUNGARIAN_MINOR),
            Plain::Text(file_format::ScaleKind::IN_SEN),
            Plain::Text(file_format::ScaleKind::IONIAN),
            Plain::Text(file_format::ScaleKind::IWATO),
            Plain::Text(file_format::ScaleKind::KUMOI),
            Plain::Text(file_format::ScaleKind::LOCRIAN),
            Plain::Text(file_format::ScaleKind::LOCRIAN_NATURAL2),
            Plain::Text(file_format::ScaleKind::LYDIAN),
            Plain::Text(file_format::ScaleKind::LYDIAN_AUGMENTED),
            Plain::Text(file_format::ScaleKind::LYDIAN_DOMINANT),
            Plain::Text(file_format::ScaleKind::MAJOR),
            Plain::Text(file_format::ScaleKind::MAJOR_BLUES),
            Plain::Text(file_format::ScaleKind::MAJOR_PENTATONIC),
            Plain::Text(file_format::ScaleKind::MARWA),
            Plain::Text(file_format::ScaleKind::MELODIC_MINOR),
            Plain::Text(file_format::ScaleKind::MINOR),
            Plain::Text(file_format::ScaleKind::MINOR_PENTATONIC),
            Plain::Text(file_format::ScaleKind::MIXOLYDIAN),
            Plain::Text(file_format::ScaleKind::MIXOLYDIAN_FLAT6),
            Plain::Text(file_format::ScaleKind::NATURAL_MINOR),
            Plain::Text(file_format::ScaleKind::NEAPOLITAN_MAJOR),
            Plain::Text(file_format::ScaleKind::NEAPOLITAN_MINOR),
            Plain::Text(file_format::ScaleKind::PERSIAN),
            Plain::Text(file_format::ScaleKind::PHRYGIAN),
            Plain::Text(file_format::ScaleKind::PHRYGIAN_DOMINANT),
            Plain::Text(file_format::ScaleKind::PROMETHEUS),
            Plain::Text(file_format::ScaleKind::PURVI),
            Plain::Text(file_format::ScaleKind::RYUKYU),
            Plain::Text(file_format::ScaleKind::TODI),
            Plain::Text(file_format::ScaleKind::UKRAINIAN_DORIAN),
            Plain::Text(file_format::ScaleKind::WHOLE_HALF_DIMINISHED),
            Plain::Text(file_format::ScaleKind::WHOLE_TONE),
            Plain::Text(file_format::ScaleKind::YO),
        ],
        in_drum_patterns: false,
        ..RowDescription::plain(
            file_format::Row::CHORD_SCALE,
            labels::MSG_CHORD_SCALE_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        lowest: Some(midi::MIN_VELOCITY),
        highest: Some(midi::MAX_VELOCITY),
        default: Some(Plain::Whole(defaults::DEFAULT_VELOCITY)),
        ..RowDescription::plain(
            file_format::Row::VELOCITY,
            labels::MSG_VELOCITY_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        kind: RowKind::Toggle,
        ..RowDescription::plain(
            file_format::Row::ACCENT,
            labels::MSG_ACCENT_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        lowest: Some(limits::MIN_PROBABILITY),
        highest: Some(limits::MAX_PROBABILITY),
        default: Some(Plain::Whole(limits::MAX_PROBABILITY)),
        ..RowDescription::plain(
            file_format::Row::PROBABILITY,
            labels::MSG_PROBABILITY_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        kind: RowKind::Toggle,
        ..RowDescription::plain(file_format::Row::GLIDE, labels::MSG_GLIDE_PATTERN_ROW_LABEL)
    },
    RowDescription {
        blank: Plain::Flag(false),
        kind: RowKind::Toggle,
        ..RowDescription::plain(file_format::Row::TIE, labels::MSG_TIE_PATTERN_ROW_LABEL)
    },
    RowDescription {
        lowest: Some(1),
        highest: Some(limits::MAX_RATCHET),
        default: Some(Plain::Whole(defaults::DEFAULT_RATCHET)),
        quiet: true,
        ..RowDescription::plain(
            file_format::Row::RATCHET,
            labels::MSG_RATCHET_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        lowest: Some(-limits::MAX_RATCHET_OFFSET),
        highest: Some(limits::MAX_RATCHET_OFFSET),
        default: Some(Plain::Whole(0)),
        quiet: true,
        ..RowDescription::plain(
            file_format::Row::RATCHET_OFFSET,
            labels::MSG_RATCHET_OFFSET_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        kind: RowKind::Toggle,
        ..RowDescription::plain(file_format::Row::GRAB, labels::MSG_GRAB_PATTERN_ROW_LABEL)
    },
    RowDescription {
        choices: &[
            Plain::Whole(0),
            Plain::Whole(1),
            Plain::Whole(2),
            Plain::Whole(3),
            Plain::Whole(4),
            Plain::Whole(5),
            Plain::Whole(6),
            Plain::Whole(7),
            Plain::Whole(8),
            Plain::Whole(9),
        ],
        kind: RowKind::ChosenSet(&[
            Plain::Whole(0),
            Plain::Whole(1),
            Plain::Whole(2),
            Plain::Whole(3),
            Plain::Whole(4),
            Plain::Whole(5),
            Plain::Whole(6),
            Plain::Whole(7),
            Plain::Whole(8),
            Plain::Whole(9),
        ]),
        ..RowDescription::plain(
            file_format::Row::KEYSWITCH,
            labels::MSG_KEYSWITCH_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        lowest: Some(0),
        highest: Some(midi::MAX_CC_VALUE),
        quiet: true,
        held_by_rest: true,
        ..RowDescription::plain(file_format::Row::CC1, labels::MSG_CC1_PATTERN_ROW_LABEL)
    },
    RowDescription {
        lowest: Some(0),
        highest: Some(midi::MAX_CC_VALUE),
        quiet: true,
        held_by_rest: true,
        ..RowDescription::plain(file_format::Row::CC2, labels::MSG_CC2_PATTERN_ROW_LABEL)
    },
    RowDescription {
        lowest: Some(0),
        highest: Some(midi::MAX_CC_VALUE),
        quiet: true,
        held_by_rest: true,
        ..RowDescription::plain(file_format::Row::CC3, labels::MSG_CC3_PATTERN_ROW_LABEL)
    },
    RowDescription {
        lowest: Some(0),
        highest: Some(midi::MAX_CC_VALUE),
        quiet: true,
        held_by_rest: true,
        ..RowDescription::plain(file_format::Row::CC4, labels::MSG_CC4_PATTERN_ROW_LABEL)
    },
    RowDescription {
        blank: Plain::Flag(false),
        kind: RowKind::Toggle,
        held_by_rest: true,
        ..RowDescription::plain(file_format::Row::SLIDE, labels::MSG_SLIDE_PATTERN_ROW_LABEL)
    },
    RowDescription {
        choices: &[Plain::Whole(1), Plain::Whole(-1)],
        blank: Plain::Whole(0),
        in_drum_patterns: false,
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::AD_NOTE,
            labels::MSG_AD_NOTE_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[Plain::Whole(1), Plain::Whole(-1)],
        blank: Plain::Whole(0),
        in_drum_patterns: false,
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::BD_NOTE,
            labels::MSG_BD_NOTE_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[Plain::Whole(1), Plain::Whole(-1)],
        blank: Plain::Whole(0),
        in_drum_patterns: false,
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::CD_NOTE,
            labels::MSG_CD_NOTE_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[Plain::Whole(1), Plain::Whole(-1)],
        blank: Plain::Whole(0),
        in_drum_patterns: false,
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::DD_NOTE,
            labels::MSG_DD_NOTE_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[Plain::Whole(1), Plain::Whole(-1)],
        blank: Plain::Whole(0),
        in_drum_patterns: false,
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::ED_NOTE,
            labels::MSG_ED_NOTE_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[Plain::Whole(1), Plain::Whole(-1)],
        blank: Plain::Whole(0),
        in_drum_patterns: false,
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::FD_NOTE,
            labels::MSG_FD_NOTE_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[Plain::Whole(1), Plain::Whole(-1)],
        blank: Plain::Whole(0),
        in_drum_patterns: false,
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::GD_NOTE,
            labels::MSG_GD_NOTE_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[Plain::Whole(1), Plain::Whole(-1)],
        blank: Plain::Whole(0),
        in_drum_patterns: false,
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::HD_NOTE,
            labels::MSG_HD_NOTE_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[Plain::Whole(1), Plain::Whole(-1)],
        blank: Plain::Whole(0),
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::AD_VELOCITY,
            labels::MSG_AD_VELOCITY_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[Plain::Whole(1), Plain::Whole(-1)],
        blank: Plain::Whole(0),
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::BD_VELOCITY,
            labels::MSG_BD_VELOCITY_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[Plain::Whole(1), Plain::Whole(-1)],
        blank: Plain::Whole(0),
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::CD_VELOCITY,
            labels::MSG_CD_VELOCITY_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[Plain::Whole(1), Plain::Whole(-1)],
        blank: Plain::Whole(0),
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::DD_VELOCITY,
            labels::MSG_DD_VELOCITY_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[Plain::Whole(1), Plain::Whole(-1)],
        blank: Plain::Whole(0),
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::ED_VELOCITY,
            labels::MSG_ED_VELOCITY_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[Plain::Whole(1), Plain::Whole(-1)],
        blank: Plain::Whole(0),
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::FD_VELOCITY,
            labels::MSG_FD_VELOCITY_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[Plain::Whole(1), Plain::Whole(-1)],
        blank: Plain::Whole(0),
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::GD_VELOCITY,
            labels::MSG_GD_VELOCITY_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[Plain::Whole(1), Plain::Whole(-1)],
        blank: Plain::Whole(0),
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::HD_VELOCITY,
            labels::MSG_HD_VELOCITY_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        reads_draws: true,
        kind: RowKind::Toggle,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::AD_RESET,
            labels::MSG_AD_RESET_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        reads_draws: true,
        kind: RowKind::Toggle,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::BD_RESET,
            labels::MSG_BD_RESET_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        reads_draws: true,
        kind: RowKind::Toggle,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::CD_RESET,
            labels::MSG_CD_RESET_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        reads_draws: true,
        kind: RowKind::Toggle,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::DD_RESET,
            labels::MSG_DD_RESET_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        reads_draws: true,
        kind: RowKind::Toggle,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::ED_RESET,
            labels::MSG_ED_RESET_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        reads_draws: true,
        kind: RowKind::Toggle,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::FD_RESET,
            labels::MSG_FD_RESET_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        reads_draws: true,
        kind: RowKind::Toggle,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::GD_RESET,
            labels::MSG_GD_RESET_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        reads_draws: true,
        kind: RowKind::Toggle,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::HD_RESET,
            labels::MSG_HD_RESET_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[
            Plain::Text(file_format::DrawName::AD),
            Plain::Text(file_format::DrawName::BD),
            Plain::Text(file_format::DrawName::CD),
            Plain::Text(file_format::DrawName::DD),
            Plain::Text(file_format::DrawName::ED),
            Plain::Text(file_format::DrawName::FD),
            Plain::Text(file_format::DrawName::GD),
            Plain::Text(file_format::DrawName::HD),
        ],
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::STOP_C1,
            labels::MSG_STOP_C1_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[
            Plain::Text(file_format::Operator::LESS),
            Plain::Text(file_format::Operator::AT_MOST),
            Plain::Text(file_format::Operator::SAME),
            Plain::Text(file_format::Operator::AT_LEAST),
            Plain::Text(file_format::Operator::MORE),
            Plain::Text(file_format::Operator::ODD),
            Plain::Text(file_format::Operator::EVEN),
            Plain::Text(file_format::Operator::DIFFERENT),
            Plain::Text(file_format::Operator::PLUS),
            Plain::Text(file_format::Operator::MINUS),
            Plain::Text(file_format::Operator::REMAINDER),
            Plain::Text(file_format::Operator::TIMES),
            Plain::Text(file_format::Operator::DIVIDED_BY),
        ],
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::STOP_C2,
            labels::MSG_STOP_C2_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::STOP_C3,
            labels::MSG_STOP_C3_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[
            Plain::Text(file_format::Operator::AT_MOST),
            Plain::Text(file_format::Operator::LESS),
            Plain::Text(file_format::Operator::SAME),
            Plain::Text(file_format::Operator::MORE),
            Plain::Text(file_format::Operator::AT_LEAST),
            Plain::Text(file_format::Operator::DIFFERENT),
        ],
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::STOP_C4,
            labels::MSG_STOP_C4_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::STOP_C5,
            labels::MSG_STOP_C5_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[
            Plain::Text(file_format::DrawName::AD),
            Plain::Text(file_format::DrawName::BD),
            Plain::Text(file_format::DrawName::CD),
            Plain::Text(file_format::DrawName::DD),
            Plain::Text(file_format::DrawName::ED),
            Plain::Text(file_format::DrawName::FD),
            Plain::Text(file_format::DrawName::GD),
            Plain::Text(file_format::DrawName::HD),
        ],
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::RESTART_C1,
            labels::MSG_RESTART_C1_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[
            Plain::Text(file_format::Operator::LESS),
            Plain::Text(file_format::Operator::AT_MOST),
            Plain::Text(file_format::Operator::SAME),
            Plain::Text(file_format::Operator::AT_LEAST),
            Plain::Text(file_format::Operator::MORE),
            Plain::Text(file_format::Operator::ODD),
            Plain::Text(file_format::Operator::EVEN),
            Plain::Text(file_format::Operator::DIFFERENT),
            Plain::Text(file_format::Operator::PLUS),
            Plain::Text(file_format::Operator::MINUS),
            Plain::Text(file_format::Operator::REMAINDER),
            Plain::Text(file_format::Operator::TIMES),
            Plain::Text(file_format::Operator::DIVIDED_BY),
        ],
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::RESTART_C2,
            labels::MSG_RESTART_C2_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::RESTART_C3,
            labels::MSG_RESTART_C3_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[
            Plain::Text(file_format::Operator::AT_MOST),
            Plain::Text(file_format::Operator::LESS),
            Plain::Text(file_format::Operator::SAME),
            Plain::Text(file_format::Operator::MORE),
            Plain::Text(file_format::Operator::AT_LEAST),
            Plain::Text(file_format::Operator::DIFFERENT),
        ],
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::RESTART_C4,
            labels::MSG_RESTART_C4_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::RESTART_C5,
            labels::MSG_RESTART_C5_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[
            Plain::Text(file_format::DrawName::AD),
            Plain::Text(file_format::DrawName::BD),
            Plain::Text(file_format::DrawName::CD),
            Plain::Text(file_format::DrawName::DD),
            Plain::Text(file_format::DrawName::ED),
            Plain::Text(file_format::DrawName::FD),
            Plain::Text(file_format::DrawName::GD),
            Plain::Text(file_format::DrawName::HD),
        ],
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::MUTE_C1,
            labels::MSG_MUTE_C1_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[
            Plain::Text(file_format::Operator::LESS),
            Plain::Text(file_format::Operator::AT_MOST),
            Plain::Text(file_format::Operator::SAME),
            Plain::Text(file_format::Operator::AT_LEAST),
            Plain::Text(file_format::Operator::MORE),
            Plain::Text(file_format::Operator::ODD),
            Plain::Text(file_format::Operator::EVEN),
            Plain::Text(file_format::Operator::DIFFERENT),
            Plain::Text(file_format::Operator::PLUS),
            Plain::Text(file_format::Operator::MINUS),
            Plain::Text(file_format::Operator::REMAINDER),
            Plain::Text(file_format::Operator::TIMES),
            Plain::Text(file_format::Operator::DIVIDED_BY),
        ],
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::MUTE_C2,
            labels::MSG_MUTE_C2_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::MUTE_C3,
            labels::MSG_MUTE_C3_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[
            Plain::Text(file_format::Operator::AT_MOST),
            Plain::Text(file_format::Operator::LESS),
            Plain::Text(file_format::Operator::SAME),
            Plain::Text(file_format::Operator::MORE),
            Plain::Text(file_format::Operator::AT_LEAST),
            Plain::Text(file_format::Operator::DIFFERENT),
        ],
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::MUTE_C4,
            labels::MSG_MUTE_C4_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        reads_draws: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::Row::MUTE_C5,
            labels::MSG_MUTE_C5_PATTERN_ROW_LABEL,
        )
    },
];

/// A row's description, by the row's name.
pub fn described(row: &str) -> Option<&'static RowDescription> {
    ROW_DESCRIPTIONS.iter().find(|found| found.name == row)
}

/// A row's label on the pattern editor's pages, or its name for a row no description has.
pub fn row_label(row: &str) -> &str {
    described(row).map_or(row, |description| description.label)
}
