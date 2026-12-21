// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set file's names, and the global settings' file's: its sections, each object's settings, and the values a setting
//! takes, each a constant every crate reads from here.

mod chords;
mod clip;
mod draws;
mod generators;
mod global;
mod instrument;
mod named;
mod pattern;
mod scene;
mod set;
mod song;
mod track;

pub use chords::{
    BassNote, ChordSymbol, DoublingWords, Omission, Tension, BASS_NOTES, CHORD_SYMBOLS,
    INTERVAL_CHORDS, OMISSIONS, OMITTED_ROLES, SCALE_CHORDS, TENSIONS,
};
pub use clip::{ClipSlotWords, FollowActionWords, MorphStyleWords, PatternOrderWords};
pub use draws::{
    DrawDirectionWords, DrawName, DrawUse, DrawWords, Operator, StatementPart, StepStatement,
    ARITHMETIC_OPERATORS, DIVIDING_OPERATORS, DRAW_NAMES, DRAW_NOTE_ROWS, DRAW_RESET_ROWS,
    DRAW_VELOCITY_ROWS, OPERATORS, PARITY_OPERATORS, RESULT_COMPARISONS, STATEMENT_OF_ROW,
    STATEMENT_PARTS, STATEMENT_ROWS, VALUE_NAMES,
};
pub use generators::{
    AccompanimentStyle, AccompanimentWords, ChordQualityWords, DriftDirection, DriftValue,
    GeneratorKind, GeneratorRestart, NamedProgressionWords, ReadyBarWords, ShapeThenWords,
    ShapeWords, StrokeWords, GENERATOR_ENABLED, GENERATOR_RESTART, PLACED_SHAPES, SHAPES,
};
pub(crate) use generators::{
    AccompanimentStyleWords, ApproachWords, ChordColorWords, SingleNotesWords, StrumDirectionWords,
    TuningWords,
};
pub use global::{GlobalWords, MidiRecordingWords};
pub(crate) use instrument::RetiredSpeechWords;
pub use instrument::{
    InstrumentWords, KeyswitchWords, SoundEngineWords, KEYSWITCH_SLOTS, KEYSWITCH_SLOT_COUNT,
};
pub use named::{GrooveWords, ScaleWords};
pub use pattern::{
    Accidental, GateModifier, PatternRowWords, PatternWords, StepDirectionWords, ACCIDENTALS,
    CC_ROWS, CHORD_ROWS, GATE_LENGTH_CHOICES, NOTE_LETTERS, PATTERN_ROWS, PITCH_ROWS,
};
pub use scene::{FadeWords, SceneWords, SectionKindWords, VelocityWords};
pub use set::{
    FileLayout, OctaveLabelsWords, SetSectionWords, SetlistWords, LIVE_OCTAVE_OFFSET,
    SET_EXTENSIONS,
};
pub use song::{
    LiveResponsivenessWords, SongWords, TimeLengthWords, BARS_WRITTEN, ONE_BAR_WRITTEN,
    TIME_CHOICES, TIME_SIGNATURE_CHOICES,
};
pub use track::{TrackTypeWords, TrackWords};
