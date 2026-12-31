// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The rows a pattern has: how each keeps and writes its steps, and what the pattern editor says of each.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_midi::{MAX_CC_VALUE, MAX_VELOCITY, MIN_VELOCITY};
use llamatron_music_theory::constants::scales;
use llamatron_strings::labels;

use crate::file::constants::file_format;
use crate::objects::song::{Song, DEFAULT_VELOCITY};
use crate::values::note::{MAX_OCTAVE, MIN_OCTAVE};

/// The velocity a step plays at where its row names none: ordinary playing, leaving room above it for accents.
pub const DEFAULT_STEP_VELOCITY: i64 = 100;
/// The least chance a step plays, as a percent.
pub const MIN_PROBABILITY: i64 = 0;
/// The most chance a step plays, as a percent.
pub const MAX_PROBABILITY: i64 = 100;
/// The chance a step plays where its row names none, as a percent.
pub const DEFAULT_PROBABILITY: i64 = 100;
/// The lowest scale degree a step names.
pub const MIN_DEGREE: i64 = 1;
/// The longest gate a step holds, in whole notes.
pub const MAX_GATE: i64 = 4;
/// The notes a step plays where its ratchet names none.
pub const DEFAULT_RATCHET: i64 = 1;
/// The most notes a ratchet plays in a step.
const MAX_RATCHET: i64 = 16;
pub const DEFAULT_RATCHET_OFFSET: i64 = 0;
/// The most semitones each note of a ratchet steps from the one before, either way.
const MAX_RATCHET_OFFSET: i64 = 24;
/// The inversions a chord step may name.
pub static INVERSIONS: &[i64] = &[1, 2, 3];

/// A value written in a table, such as a row's default or one of its choices: text, a whole number, or a list of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Plain {
    Text(&'static str),
    Whole(i64),
    Flag(bool),
    Null,
    List(&'static [Plain]),
}

/// A plain value as data.
pub fn plain_data(plain: &Plain) -> Data {
    match plain {
        Plain::Text(text) => Data::text(text),
        Plain::Whole(whole) => Data::whole(*whole),
        Plain::Flag(flag) => Data::Bool(*flag),
        Plain::Null => Data::Null,
        Plain::List(items) => Data::List(items.iter().map(plain_data).collect()),
    }
}

/// How a pattern keeps and writes a row's steps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum RowStorage {
    Plain,
    Toggle,
    ChosenSet(&'static [Plain]),
}

/// A row of a pattern: how the pattern stores and writes its steps, and what the pattern editor says of it, its lowest
/// and highest number, its default, the song's value that a new note and `Bksp` copy to it, whether a blank step is
/// quiet, its choices, what a blank step has, and whether drum patterns have it.
#[derive(Debug)]
pub struct RowDescription {
    pub name: &'static str,
    /// The row's label on the pattern editor's pages.
    pub(crate) label: &'static str,
    pub(crate) kind: RowStorage,
    /// Whether a rest still holds the row's value, which erasing a step's note leaves.
    pub(crate) held_by_rest: bool,
    pub lowest: Option<i64>,
    pub highest: Option<i64>,
    pub default: Option<Plain>,
    pub(crate) copied_from: Option<fn(&Song) -> i64>,
    pub quiet: bool,
    pub choices: &'static [Plain],
    pub blank: Plain,
    pub in_drum_patterns: bool,
    /// Whether a value on the row reads a draw: a draw's note, velocity or reset.
    pub reads_draws: bool,
    /// The kind of row a key edits it as, where how it is kept and its choices do not say it.
    pub(crate) edit_kind: Option<RowKind>,
    /// What a step's cell on the row shows.
    pub(crate) cell: CellText,
}

/// A plain value as text, a choice's name where its file word is what a person reads.
pub(crate) fn plain_text(value: &Plain) -> String {
    match value {
        Plain::Text(text) => text.to_string(),
        Plain::Whole(whole) => whole.to_string(),
        Plain::Flag(flag) => if *flag { "True" } else { "False" }.to_string(),
        _ => String::new(),
    }
}

/// What a step's cell on a row shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CellText {
    /// The value, a toggle's mark on a toggle, nothing on a rest of a row taking no value on a rest.
    Value,
    /// The value as the step stores it, on a note only.
    NoteValue,
    /// A step's use of a draw: adds, subtracts, or off.
    DrawUse,
}

/// The kinds of row of a pattern's steps, each with the acts its keys make; a numbered cycle is a row of choices that
/// are numbers, such as a draw's use, whose digit typed chooses one (3221 A).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowKind {
    Cycle,
    NumberedCycle,
    Toggle,
    KeyswitchSlot,
    Number,
}

impl RowDescription {
    /// A row as most are: kept as it is written, part of a step's note, meaning the same on drums, any value, nothing chosen from, a blank step holding nothing and sounding as the row before
    /// it does, in drum patterns too, reading no Draw, its keys editing it as how it is kept and its choices say. A
    /// row's description names only what differs.
    pub(crate) const fn plain(name: &'static str, label: &'static str) -> RowDescription {
        RowDescription {
            name,
            label,
            kind: RowStorage::Plain,
            held_by_rest: false,
            lowest: None,
            highest: None,
            default: None,
            copied_from: None,
            quiet: false,
            choices: &[],
            blank: Plain::Null,
            in_drum_patterns: true,
            reads_draws: false,
            edit_kind: None,
            cell: CellText::Value,
        }
    }

    /// The row as a step's use of a draw: adding or subtracting the draw's value, a blank step using none, a rest still
    /// using it, and its cell showing the use.
    pub(crate) const fn into_draw_use(self) -> RowDescription {
        RowDescription {
            choices: &[
                Plain::Whole(file_format::DrawUse::ADD),
                Plain::Whole(file_format::DrawUse::SUBTRACT),
            ],
            blank: Plain::Whole(0),
            reads_draws: true,
            held_by_rest: true,
            cell: CellText::DrawUse,
            ..self
        }
    }

    /// Whether the pattern keeps the row as a toggle, on or off.
    pub(crate) fn is_toggle(&self) -> bool {
        self.kind == RowStorage::Toggle
    }
}

pub static ROW_DESCRIPTIONS: &[RowDescription] = &[
    RowDescription {
        lowest: Some(MIN_DEGREE),
        ..RowDescription::plain(
            file_format::PatternRowWords::DEGREE,
            labels::MSG_DEGREE_PATTERN_ROW_LABEL,
        )
    },
    RowDescription::plain(file_format::PatternRowWords::GATE, labels::MSG_GATE_PATTERN_ROW_LABEL),
    RowDescription {
        choices: &[
            Plain::Text(file_format::GateModifier::DOTTED),
            Plain::Text(file_format::GateModifier::TRIPLET),
        ],
        cell: CellText::NoteValue,
        ..RowDescription::plain(
            file_format::PatternRowWords::DOT,
            labels::MSG_DOT_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[
            Plain::Text(file_format::Accidental::SHARP),
            Plain::Text(file_format::Accidental::FLAT),
        ],
        ..RowDescription::plain(
            file_format::PatternRowWords::ACCIDENTAL,
            labels::MSG_ACCIDENTAL_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        lowest: Some(MIN_OCTAVE),
        highest: Some(MAX_OCTAVE),
        ..RowDescription::plain(
            file_format::PatternRowWords::OCTAVE,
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
        ..RowDescription::plain(
            file_format::PatternRowWords::CHORD,
            labels::MSG_CHORD_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[Plain::Whole(1), Plain::Whole(2), Plain::Whole(3)],
        in_drum_patterns: false,
        ..RowDescription::plain(
            file_format::PatternRowWords::INVERSION,
            labels::MSG_INVERSION_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[
            Plain::Text(file_format::DoublingWords::LOW_UP),
            Plain::Text(file_format::DoublingWords::ALL_UP),
            Plain::Text(file_format::DoublingWords::ALL_DOWN),
            Plain::Text(file_format::DoublingWords::TOP_DOWN),
        ],
        in_drum_patterns: false,
        ..RowDescription::plain(
            file_format::PatternRowWords::DOUBLE,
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
        ..RowDescription::plain(
            file_format::PatternRowWords::OMIT,
            labels::MSG_OMIT_PATTERN_ROW_LABEL,
        )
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
        ..RowDescription::plain(
            file_format::PatternRowWords::BASS,
            labels::MSG_BASS_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        in_drum_patterns: false,
        kind: RowStorage::Toggle,
        ..RowDescription::plain(
            file_format::PatternRowWords::BASS_OCTAVE,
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
        kind: RowStorage::ChosenSet(&[
            Plain::Text(file_format::Tension::FLAT_NINTH),
            Plain::Text(file_format::Tension::NINTH),
            Plain::Text(file_format::Tension::SHARP_NINTH),
            Plain::Text(file_format::Tension::ELEVENTH),
            Plain::Text(file_format::Tension::SHARP_ELEVENTH),
            Plain::Text(file_format::Tension::FLAT_THIRTEENTH),
            Plain::Text(file_format::Tension::THIRTEENTH),
        ]),
        ..RowDescription::plain(
            file_format::PatternRowWords::TENSION,
            labels::MSG_TENSION_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        choices: &[
            Plain::Text(scales::ScaleTypeWords::AEOLIAN),
            Plain::Text(scales::ScaleTypeWords::ALTERED),
            Plain::Text(scales::ScaleTypeWords::AUGMENTED),
            Plain::Text(scales::ScaleTypeWords::BEBOP_DOMINANT),
            Plain::Text(scales::ScaleTypeWords::BEBOP_MAJOR),
            Plain::Text(scales::ScaleTypeWords::BLUES),
            Plain::Text(scales::ScaleTypeWords::CHROMATIC),
            Plain::Text(scales::ScaleTypeWords::DORIAN),
            Plain::Text(scales::ScaleTypeWords::DORIAN_FLAT2),
            Plain::Text(scales::ScaleTypeWords::DOUBLE_HARMONIC),
            Plain::Text(scales::ScaleTypeWords::EGYPTIAN),
            Plain::Text(scales::ScaleTypeWords::ENIGMATIC),
            Plain::Text(scales::ScaleTypeWords::HALF_WHOLE_DIMINISHED),
            Plain::Text(scales::ScaleTypeWords::HARMONIC_MAJOR),
            Plain::Text(scales::ScaleTypeWords::HARMONIC_MINOR),
            Plain::Text(scales::ScaleTypeWords::HIRAJOSHI),
            Plain::Text(scales::ScaleTypeWords::HUNGARIAN_MAJOR),
            Plain::Text(scales::ScaleTypeWords::HUNGARIAN_MINOR),
            Plain::Text(scales::ScaleTypeWords::IN_SEN),
            Plain::Text(scales::ScaleTypeWords::IONIAN),
            Plain::Text(scales::ScaleTypeWords::IWATO),
            Plain::Text(scales::ScaleTypeWords::KUMOI),
            Plain::Text(scales::ScaleTypeWords::LOCRIAN),
            Plain::Text(scales::ScaleTypeWords::LOCRIAN_NATURAL2),
            Plain::Text(scales::ScaleTypeWords::LYDIAN),
            Plain::Text(scales::ScaleTypeWords::LYDIAN_AUGMENTED),
            Plain::Text(scales::ScaleTypeWords::LYDIAN_DOMINANT),
            Plain::Text(scales::ScaleTypeWords::MAJOR),
            Plain::Text(scales::ScaleTypeWords::MAJOR_BLUES),
            Plain::Text(scales::ScaleTypeWords::MAJOR_PENTATONIC),
            Plain::Text(scales::ScaleTypeWords::MARWA),
            Plain::Text(scales::ScaleTypeWords::MELODIC_MINOR),
            Plain::Text(scales::ScaleTypeWords::MINOR),
            Plain::Text(scales::ScaleTypeWords::MINOR_PENTATONIC),
            Plain::Text(scales::ScaleTypeWords::MIXOLYDIAN),
            Plain::Text(scales::ScaleTypeWords::MIXOLYDIAN_FLAT6),
            Plain::Text(scales::ScaleTypeWords::NATURAL_MINOR),
            Plain::Text(scales::ScaleTypeWords::NEAPOLITAN_MAJOR),
            Plain::Text(scales::ScaleTypeWords::NEAPOLITAN_MINOR),
            Plain::Text(scales::ScaleTypeWords::PERSIAN),
            Plain::Text(scales::ScaleTypeWords::PHRYGIAN),
            Plain::Text(scales::ScaleTypeWords::PHRYGIAN_DOMINANT),
            Plain::Text(scales::ScaleTypeWords::PROMETHEUS),
            Plain::Text(scales::ScaleTypeWords::PURVI),
            Plain::Text(scales::ScaleTypeWords::RYUKYU),
            Plain::Text(scales::ScaleTypeWords::TODI),
            Plain::Text(scales::ScaleTypeWords::UKRAINIAN_DORIAN),
            Plain::Text(scales::ScaleTypeWords::WHOLE_HALF_DIMINISHED),
            Plain::Text(scales::ScaleTypeWords::WHOLE_TONE),
            Plain::Text(scales::ScaleTypeWords::YO),
        ],
        in_drum_patterns: false,
        ..RowDescription::plain(
            file_format::PatternRowWords::CHORD_SCALE,
            labels::MSG_CHORD_SCALE_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        lowest: Some(MIN_VELOCITY),
        highest: Some(MAX_VELOCITY),
        default: Some(Plain::Whole(DEFAULT_STEP_VELOCITY)),
        copied_from: Some(|song| song.get(&DEFAULT_VELOCITY)),
        ..RowDescription::plain(
            file_format::PatternRowWords::VELOCITY,
            labels::MSG_VELOCITY_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        kind: RowStorage::Toggle,
        ..RowDescription::plain(
            file_format::PatternRowWords::ACCENT,
            labels::MSG_ACCENT_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        lowest: Some(MIN_PROBABILITY),
        highest: Some(MAX_PROBABILITY),
        default: Some(Plain::Whole(DEFAULT_PROBABILITY)),
        ..RowDescription::plain(
            file_format::PatternRowWords::PROBABILITY,
            labels::MSG_PROBABILITY_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        kind: RowStorage::Toggle,
        ..RowDescription::plain(
            file_format::PatternRowWords::GLIDE,
            labels::MSG_GLIDE_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        kind: RowStorage::Toggle,
        ..RowDescription::plain(
            file_format::PatternRowWords::TIE,
            labels::MSG_TIE_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        lowest: Some(1),
        highest: Some(MAX_RATCHET),
        default: Some(Plain::Whole(DEFAULT_RATCHET)),
        quiet: true,
        ..RowDescription::plain(
            file_format::PatternRowWords::RATCHET,
            labels::MSG_RATCHET_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        lowest: Some(-MAX_RATCHET_OFFSET),
        highest: Some(MAX_RATCHET_OFFSET),
        default: Some(Plain::Whole(DEFAULT_RATCHET_OFFSET)),
        quiet: true,
        ..RowDescription::plain(
            file_format::PatternRowWords::RATCHET_OFFSET,
            labels::MSG_RATCHET_OFFSET_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        kind: RowStorage::Toggle,
        ..RowDescription::plain(
            file_format::PatternRowWords::GRAB,
            labels::MSG_GRAB_PATTERN_ROW_LABEL,
        )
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
        kind: RowStorage::ChosenSet(&[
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
        edit_kind: Some(RowKind::Number),
        ..RowDescription::plain(
            file_format::PatternRowWords::KEYSWITCH,
            labels::MSG_KEYSWITCH_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        lowest: Some(0),
        highest: Some(MAX_CC_VALUE),
        quiet: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::PatternRowWords::CC1,
            labels::MSG_CC1_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        lowest: Some(0),
        highest: Some(MAX_CC_VALUE),
        quiet: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::PatternRowWords::CC2,
            labels::MSG_CC2_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        lowest: Some(0),
        highest: Some(MAX_CC_VALUE),
        quiet: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::PatternRowWords::CC3,
            labels::MSG_CC3_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        lowest: Some(0),
        highest: Some(MAX_CC_VALUE),
        quiet: true,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::PatternRowWords::CC4,
            labels::MSG_CC4_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        kind: RowStorage::Toggle,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::PatternRowWords::SLIDE,
            labels::MSG_SLIDE_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        in_drum_patterns: false,
        ..RowDescription::plain(
            file_format::PatternRowWords::AD_NOTE,
            labels::MSG_AD_NOTE_PATTERN_ROW_LABEL,
        )
        .into_draw_use()
    },
    RowDescription {
        in_drum_patterns: false,
        ..RowDescription::plain(
            file_format::PatternRowWords::BD_NOTE,
            labels::MSG_BD_NOTE_PATTERN_ROW_LABEL,
        )
        .into_draw_use()
    },
    RowDescription {
        in_drum_patterns: false,
        ..RowDescription::plain(
            file_format::PatternRowWords::CD_NOTE,
            labels::MSG_CD_NOTE_PATTERN_ROW_LABEL,
        )
        .into_draw_use()
    },
    RowDescription {
        in_drum_patterns: false,
        ..RowDescription::plain(
            file_format::PatternRowWords::DD_NOTE,
            labels::MSG_DD_NOTE_PATTERN_ROW_LABEL,
        )
        .into_draw_use()
    },
    RowDescription {
        in_drum_patterns: false,
        ..RowDescription::plain(
            file_format::PatternRowWords::ED_NOTE,
            labels::MSG_ED_NOTE_PATTERN_ROW_LABEL,
        )
        .into_draw_use()
    },
    RowDescription {
        in_drum_patterns: false,
        ..RowDescription::plain(
            file_format::PatternRowWords::FD_NOTE,
            labels::MSG_FD_NOTE_PATTERN_ROW_LABEL,
        )
        .into_draw_use()
    },
    RowDescription {
        in_drum_patterns: false,
        ..RowDescription::plain(
            file_format::PatternRowWords::GD_NOTE,
            labels::MSG_GD_NOTE_PATTERN_ROW_LABEL,
        )
        .into_draw_use()
    },
    RowDescription {
        in_drum_patterns: false,
        ..RowDescription::plain(
            file_format::PatternRowWords::HD_NOTE,
            labels::MSG_HD_NOTE_PATTERN_ROW_LABEL,
        )
        .into_draw_use()
    },
    RowDescription::plain(
        file_format::PatternRowWords::AD_VELOCITY,
        labels::MSG_AD_VELOCITY_PATTERN_ROW_LABEL,
    )
    .into_draw_use(),
    RowDescription::plain(
        file_format::PatternRowWords::BD_VELOCITY,
        labels::MSG_BD_VELOCITY_PATTERN_ROW_LABEL,
    )
    .into_draw_use(),
    RowDescription::plain(
        file_format::PatternRowWords::CD_VELOCITY,
        labels::MSG_CD_VELOCITY_PATTERN_ROW_LABEL,
    )
    .into_draw_use(),
    RowDescription::plain(
        file_format::PatternRowWords::DD_VELOCITY,
        labels::MSG_DD_VELOCITY_PATTERN_ROW_LABEL,
    )
    .into_draw_use(),
    RowDescription::plain(
        file_format::PatternRowWords::ED_VELOCITY,
        labels::MSG_ED_VELOCITY_PATTERN_ROW_LABEL,
    )
    .into_draw_use(),
    RowDescription::plain(
        file_format::PatternRowWords::FD_VELOCITY,
        labels::MSG_FD_VELOCITY_PATTERN_ROW_LABEL,
    )
    .into_draw_use(),
    RowDescription::plain(
        file_format::PatternRowWords::GD_VELOCITY,
        labels::MSG_GD_VELOCITY_PATTERN_ROW_LABEL,
    )
    .into_draw_use(),
    RowDescription::plain(
        file_format::PatternRowWords::HD_VELOCITY,
        labels::MSG_HD_VELOCITY_PATTERN_ROW_LABEL,
    )
    .into_draw_use(),
    RowDescription {
        blank: Plain::Flag(false),
        reads_draws: true,
        kind: RowStorage::Toggle,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::PatternRowWords::AD_RESET,
            labels::MSG_AD_RESET_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        reads_draws: true,
        kind: RowStorage::Toggle,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::PatternRowWords::BD_RESET,
            labels::MSG_BD_RESET_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        reads_draws: true,
        kind: RowStorage::Toggle,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::PatternRowWords::CD_RESET,
            labels::MSG_CD_RESET_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        reads_draws: true,
        kind: RowStorage::Toggle,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::PatternRowWords::DD_RESET,
            labels::MSG_DD_RESET_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        reads_draws: true,
        kind: RowStorage::Toggle,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::PatternRowWords::ED_RESET,
            labels::MSG_ED_RESET_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        reads_draws: true,
        kind: RowStorage::Toggle,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::PatternRowWords::FD_RESET,
            labels::MSG_FD_RESET_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        reads_draws: true,
        kind: RowStorage::Toggle,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::PatternRowWords::GD_RESET,
            labels::MSG_GD_RESET_PATTERN_ROW_LABEL,
        )
    },
    RowDescription {
        blank: Plain::Flag(false),
        reads_draws: true,
        kind: RowStorage::Toggle,
        held_by_rest: true,
        ..RowDescription::plain(
            file_format::PatternRowWords::HD_RESET,
            labels::MSG_HD_RESET_PATTERN_ROW_LABEL,
        )
    },
];

/// The value of the song that a step of a row copies, as the step stores it: none for the row's default, and on a row
/// that copies nothing.
pub(crate) fn copied_value(row: &str, song: &Song) -> Option<Data> {
    let description = described(row)?;
    let copied = Plain::Whole(description.copied_from?(song));
    (description.default != Some(copied)).then(|| plain_data(&copied))
}

/// Whether a new note copies a step's value in a row from the song.
pub fn copies_song_value(row: &str) -> bool {
    described(row).is_some_and(|description| description.copied_from.is_some())
}

/// A row's description, by the row's name.
pub(crate) fn described(row: &str) -> Option<&'static RowDescription> {
    ROW_DESCRIPTIONS.iter().find(|found| found.name == row)
}

/// Whether a step's value in a row can use a draw.
pub fn reads_draws(row: &str) -> bool {
    described(row).is_some_and(|description| description.reads_draws)
}

/// A row's label on the pattern editor's pages, or its name for a row no description has.
pub fn row_label(row: &str) -> &str {
    described(row).map_or(row, |description| description.label)
}
