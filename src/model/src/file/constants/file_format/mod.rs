// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set file's names: its sections, each object's settings, and the values a setting takes, each a constant every
//! crate reads from here.

mod chords;
mod clip;
mod draws;
mod generators;
mod instrument;
mod named;
mod pattern;
mod scene;
mod set;
mod song;
mod track;

pub use chords::{
    BassNote, ChordSymbol, DoublingWords, Omission, Tension, BASS_NOTES, CHORD_SYMBOLS, DOUBLINGS,
    INTERVAL_CHORDS, OMISSIONS, OMITTED_ROLES, PROGRESSION_CHORDS, SCALE_CHORDS, TENSIONS,
};
pub use clip::{
    ClipSlotWords, FollowActionWords, PatternOrderWords, FOLLOW_ACTION_CHOICES,
    MORPH_STYLE_CHOICES, PATTERN_ORDERS,
};
pub use draws::{
    DrawDirection, DrawName, DrawUse, DrawWords, Operator, StatementPart, StepStatement,
    ARITHMETIC_OPERATORS, COMPARING_OPERATORS, DIVIDING_OPERATORS, DRAW_DIRECTIONS, DRAW_NAMES,
    DRAW_NOTE_ROWS, DRAW_RESET_ROWS, DRAW_VELOCITY_ROWS, OPERATORS, PARITY_OPERATORS,
    REGISTER_USES, RESULT_COMPARISONS, STATEMENTS_CUTTING_A_PASS, STATEMENT_OF_ROW,
    STATEMENT_PARTS, STATEMENT_ROWS, VALUE_NAMES,
};
pub use generators::{
    AccompanimentStyle, AccompanimentWords, Approach, ChordColor, ChordQualityWords,
    DriftDirection, DriftValue, DriftVersion, GeneratorKind, GeneratorRestart,
    NamedProgressionWords, ReadyBarWords, ShapePartWords, ShapeThen, ShapeWords, SingleNotes,
    StrokeWords, StrumDirection, TuningWords, APPROACHES, CHORD_COLORS, DRIFT_DIRECTIONS,
    DRIFT_VERSIONS, GENERATOR_ENABLED, GENERATOR_RESTART, PLACED_SHAPES, RESTARTS, SHAPES,
    SHAPE_PARTS, SHAPE_SETTING, SHAPE_THENS, SINGLE_NOTES, STROKES, TUNINGS,
};
pub use instrument::{
    InstrumentKind, InstrumentRole, InstrumentWords, KeyswitchWords, FLUIDSYNTH_DEVICE,
    INSTRUMENT_KINDS, INSTRUMENT_ROLES, KEYSWITCH_SLOTS, KEYSWITCH_SLOT_COUNT,
};
pub use named::{ChainWords, GrooveWords, ScaleWords, CHAIN_KIND};
pub use pattern::{
    Accidental, GateModifier, PatternRowWords, PatternWords, StepDirectionWords, ACCIDENTALS,
    CC_ROWS, CHORD_ROWS, DIRECTIONS, FORWARD, GATE_LENGTH_CHOICES, NOTE_LETTERS, PATTERN_ROWS,
    PITCH_ROWS,
};
pub use scene::{
    RampPartWords, RampWayWords, SceneWords, SectionKindWords, VelocityWords, RAMP_PARTS,
    RAMP_WAYS, SECTION_KINDS, TEMPO_RAMP_SETTINGS, VELOCITY_RAMP_SETTINGS, VELOCITY_SETTINGS,
};
pub use set::{
    FileLayout, OctaveLabelsWords, SetSectionWords, SetlistWords, LIVE_OCTAVE_OFFSET,
    OCTAVE_LABEL_CHOICES, OPEN_GENERATOR_TYPES,
};
pub use song::{
    LiveResponsivenessWords, MixerWords, SongWords, TimeLengthWords, BARS_WRITTEN,
    LIVE_RESPONSIVENESSES, ONE_BAR_WRITTEN, STEP_SIZE_CHOICES, TIME_CHOICES,
    TIME_SIGNATURE_CHOICES, VISUALIZER_NAMES,
};
pub use track::TrackWords;
