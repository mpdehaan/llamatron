// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chords generator's settings, each declared once and reached through its declaration (`chords.get(&MODE)`): its
//! Mode, its progression's chords and each chord's accidental, inversion, scale, quality and tensions, the chord its Auto
//! chord builds, and how it voices its chords; and its layout, in its file's order. What reads more than one setting
//! stays a function here: a progression's row read as one value for each of its chords, whether it voices its chords,
//! and a voicing whose octaves cross left out as it is read.

use std::ops::RangeInclusive;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasSettings, ObjectLayout, ObjectSetting, SettingsTab};
use llamatron_core::editing::kinds::choice::{ChoiceKind, NamedWords};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_core::editing::word::ClosedSet;
use llamatron_music_theory::constants::scales::ScaleTypeWords;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, labels, TemplateValue};

use crate::constants::tabs;
use crate::file::constants::file_format::{
    self, Accidental, ChordQualityWords, ChordSymbol, NamedProgressionWords, PatternRowWords,
    SetSectionWords, StatementPart, TrackWords,
};
use crate::kinds::checked::CheckedDataKind;
use crate::objects::generators::constants::generators;
use crate::objects::generators::{
    enabled_entry, every_entry, followed_track_entry, GeneratorSettings, GeneratorSettingsContext,
    CHORDS_FROM, EVERY, RESTART,
};
use crate::objects::pattern::rows::{plain_data, Plain};
use crate::objects::track::settings::octave;
use crate::schema::validation::{as_value_of, refused_unless, KnownNames};
use crate::values::note::{MAX_OCTAVE, MIN_OCTAVE};

/// The fewest chords a progression has.
pub const MIN_PROGRESSION_CHORDS: i64 = 1;
/// The most chords a progression has.
pub const MAX_PROGRESSION_CHORDS: i64 = 32;
/// The lowest scale degree a progression's chord stands on.
pub const MIN_PROGRESSION_DEGREE: i64 = 1;
/// The highest scale degree a progression's chord stands on.
pub const MAX_PROGRESSION_DEGREE: i64 = 7;
/// The highest inversion a progression's chord is played in.
pub const MAX_PROGRESSION_INVERSION: i64 = 2;

pub const MSG_LABEL: &str = "Chords";
pub const MSG_CAPTION_WORD: &str = "chords";
pub const MSG_CHANGED_WORD: &str = "Chords";
pub const MSG_TAB_LABEL: &str = "Chords";
pub const MSG_PROGRESSION_HEADING: &str = "Progression";
pub const MSG_FOLLOW_HEADING: &str = "Follow";
pub const MSG_CHORDS_FROM_LABEL: &str = "Chords from";
pub const MSG_AUTOCHORD_HEADING: &str = "AutoChord";
pub const MSG_CHORD_LABEL: &str = "Chord";
pub const MSG_NOTE_ON_TOP_LABEL: &str = "Note on top";
pub const MSG_VOICING_HEADING: &str = "Voicing";
pub const MSG_VOICE_LEADING_LABEL: &str = "Voice leading";
pub const MSG_KEEP_THE_ROOT_IN_THE_BASS_LABEL: &str = "Keep the root in the bass";
pub const MSG_MODE_LABEL: &str = "Mode";
pub const MSG_FROM_SCALE_NAME: &str = "From scale";
pub const MSG_MAJOR_NAME: &str = "Major";
pub const MSG_MINOR_NAME: &str = "Minor";
pub const MSG_AUGMENTED_NAME: &str = "Augmented";
pub const MSG_DIMINISHED_NAME: &str = "Diminished";
pub const MSG_POWER_NAME: &str = "Power";
pub const MSG_VOICING_NAME: &str = "Voicing";
pub const MSG_PROGRESSION_NAME: &str = "Progression";
pub const MSG_AUTOCHORD_NAME: &str = "AutoChord";
pub const MSG_FOLLOW_PROGRESSION_NAME: &str = "Follow Progression";

/// The degree a progression plays where it names no chord.
const FIRST_DEGREE: i64 = 1;
/// The octaves a Chords voices its chords between where it names none: from 4 to 6.
const DEFAULT_LOWEST_OCTAVE: i64 = 4;
const DEFAULT_HIGHEST_OCTAVE: i64 = 6;

/// What a Chords generator does to a clip's notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChordsMode {
    Voicing,
    Progression,
    FollowProgression,
    AutoChord,
}

impl ClosedSet for ChordsMode {
    const ALL: &'static [ChordsMode] = &[
        ChordsMode::Voicing,
        ChordsMode::Progression,
        ChordsMode::FollowProgression,
        ChordsMode::AutoChord,
    ];
    const WORDS: &'static [&'static str] = &[
        generators::VOICING,
        generators::PROGRESSION,
        generators::FOLLOW_PROGRESSION,
        generators::AUTO_CHORD,
    ];
}

/// Each mode's word and the name a page shows it by, in the order a page lists them, by name.
static MODE_NAMES: &[(&str, &str)] = &[
    (generators::AUTO_CHORD, MSG_AUTOCHORD_NAME),
    (generators::FOLLOW_PROGRESSION, MSG_FOLLOW_PROGRESSION_NAME),
    (generators::PROGRESSION, MSG_PROGRESSION_NAME),
    (generators::VOICING, MSG_VOICING_NAME),
];

/// The chord an Auto chord builds on each note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutoChordKind {
    FromScale,
    Major,
    Minor,
    Augmented,
    Diminished,
    Power,
}

impl ClosedSet for AutoChordKind {
    const ALL: &'static [AutoChordKind] = &[
        AutoChordKind::FromScale,
        AutoChordKind::Major,
        AutoChordKind::Minor,
        AutoChordKind::Augmented,
        AutoChordKind::Diminished,
        AutoChordKind::Power,
    ];
    const WORDS: &'static [&'static str] = &[
        generators::FROM_SCALE,
        ChordQualityWords::MAJOR,
        NamedProgressionWords::MINOR,
        ChordQualityWords::AUGMENTED,
        ChordQualityWords::DIMINISHED,
        generators::POWER,
    ];
}

/// Each Auto chord's word and the name a page shows it by.
static AUTO_CHORD_NAMES: &[(&str, &str)] = &[
    (generators::FROM_SCALE, MSG_FROM_SCALE_NAME),
    (ChordQualityWords::MAJOR, MSG_MAJOR_NAME),
    (NamedProgressionWords::MINOR, MSG_MINOR_NAME),
    (ChordQualityWords::AUGMENTED, MSG_AUGMENTED_NAME),
    (ChordQualityWords::DIMINISHED, MSG_DIMINISHED_NAME),
    (generators::POWER, MSG_POWER_NAME),
];

/// The accidentals a chord of a progression may name.
static ACCIDENTAL_VALUES: &[Plain] =
    &[Plain::Text(Accidental::SHARP), Plain::Text(Accidental::FLAT)];
/// The inversions a chord of a progression may name: its first and its second.
static INVERSION_VALUES: &[Plain] = &[Plain::Whole(1), Plain::Whole(2)];
/// The scale types a chord of a progression may borrow.
static SCALE_VALUES: &[Plain] = &[
    Plain::Text(ScaleTypeWords::ALTERED),
    Plain::Text(ScaleTypeWords::AUGMENTED),
    Plain::Text(ScaleTypeWords::BEBOP_DOMINANT),
    Plain::Text(ScaleTypeWords::BEBOP_MAJOR),
    Plain::Text(ScaleTypeWords::BLUES),
    Plain::Text(ScaleTypeWords::CHROMATIC),
    Plain::Text(ScaleTypeWords::DORIAN),
    Plain::Text(ScaleTypeWords::DORIAN_FLAT2),
    Plain::Text(ScaleTypeWords::DOUBLE_HARMONIC),
    Plain::Text(ScaleTypeWords::EGYPTIAN),
    Plain::Text(ScaleTypeWords::ENIGMATIC),
    Plain::Text(ScaleTypeWords::HALF_WHOLE_DIMINISHED),
    Plain::Text(ScaleTypeWords::HARMONIC_MAJOR),
    Plain::Text(ScaleTypeWords::HARMONIC_MINOR),
    Plain::Text(ScaleTypeWords::HIRAJOSHI),
    Plain::Text(ScaleTypeWords::HUNGARIAN_MAJOR),
    Plain::Text(ScaleTypeWords::HUNGARIAN_MINOR),
    Plain::Text(ScaleTypeWords::IN_SEN),
    Plain::Text(ScaleTypeWords::IWATO),
    Plain::Text(ScaleTypeWords::KUMOI),
    Plain::Text(ScaleTypeWords::LOCRIAN),
    Plain::Text(ScaleTypeWords::LOCRIAN_NATURAL2),
    Plain::Text(ScaleTypeWords::LYDIAN),
    Plain::Text(ScaleTypeWords::LYDIAN_AUGMENTED),
    Plain::Text(ScaleTypeWords::LYDIAN_DOMINANT),
    Plain::Text(ScaleTypeWords::MAJOR),
    Plain::Text(ScaleTypeWords::MAJOR_BLUES),
    Plain::Text(ScaleTypeWords::MAJOR_PENTATONIC),
    Plain::Text(ScaleTypeWords::MARWA),
    Plain::Text(ScaleTypeWords::MELODIC_MINOR),
    Plain::Text(ScaleTypeWords::MINOR),
    Plain::Text(ScaleTypeWords::MINOR_PENTATONIC),
    Plain::Text(ScaleTypeWords::MIXOLYDIAN),
    Plain::Text(ScaleTypeWords::MIXOLYDIAN_FLAT6),
    Plain::Text(ScaleTypeWords::NEAPOLITAN_MAJOR),
    Plain::Text(ScaleTypeWords::NEAPOLITAN_MINOR),
    Plain::Text(ScaleTypeWords::PERSIAN),
    Plain::Text(ScaleTypeWords::PHRYGIAN),
    Plain::Text(ScaleTypeWords::PHRYGIAN_DOMINANT),
    Plain::Text(ScaleTypeWords::PROMETHEUS),
    Plain::Text(ScaleTypeWords::PURVI),
    Plain::Text(ScaleTypeWords::RYUKYU),
    Plain::Text(ScaleTypeWords::TODI),
    Plain::Text(ScaleTypeWords::UKRAINIAN_DORIAN),
    Plain::Text(ScaleTypeWords::WHOLE_HALF_DIMINISHED),
    Plain::Text(ScaleTypeWords::WHOLE_TONE),
    Plain::Text(ScaleTypeWords::YO),
];
/// The qualities a chord of a progression may name.
static QUALITY_VALUES: &[Plain] = &[
    Plain::Text(ChordSymbol::MAJOR),
    Plain::Text(ChordSymbol::MINOR),
    Plain::Text(ChordSymbol::SUS2),
    Plain::Text(ChordSymbol::SUS4),
    Plain::Text(ChordSymbol::DIMINISHED),
    Plain::Text(ChordSymbol::AUGMENTED),
    Plain::Text(ChordSymbol::POWER),
    Plain::Text(ChordSymbol::MAJOR6),
    Plain::Text(ChordSymbol::MINOR6),
    Plain::Text(ChordSymbol::DOMINANT7),
    Plain::Text(ChordSymbol::MAJOR7),
    Plain::Text(ChordSymbol::MINOR7),
    Plain::Text(ChordSymbol::MINOR_MAJOR7),
    Plain::Text(ChordSymbol::DIMINISHED7),
    Plain::Text(ChordSymbol::HALF_DIMINISHED7),
    Plain::Text(ChordSymbol::AUGMENTED7),
    Plain::Text(ChordSymbol::AUGMENTED_MAJOR7),
    Plain::Text(ChordSymbol::DOMINANT7_SUS4),
    Plain::Text(ChordSymbol::ADD9),
    Plain::Text(ChordSymbol::MINOR_ADD9),
    Plain::Text(ChordSymbol::DOMINANT9),
    Plain::Text(ChordSymbol::MAJOR9),
    Plain::Text(ChordSymbol::MINOR9),
    Plain::Text(ChordSymbol::DOMINANT11),
    Plain::Text(ChordSymbol::MAJOR11),
    Plain::Text(ChordSymbol::MINOR11),
    Plain::Text(ChordSymbol::DOMINANT13),
    Plain::Text(ChordSymbol::MAJOR13),
    Plain::Text(ChordSymbol::MINOR13),
];

/// What it does to a clip's notes, each shown by its name; voicing where left out.
pub static MODE: Setting<ChoiceKind<ChordsMode, NamedWords>> =
    Setting::new(generators::MODE, MSG_MODE_LABEL, ChoiceKind::only_named(MODE_NAMES))
        .defaulting_to(ChordsMode::Voicing);
/// Its progression's chords, by degree; left out, the first degree alone.
pub static PROGRESSION: Setting<CheckedDataKind> =
    Setting::optional(generators::CHORDS, MSG_LABEL, CheckedDataKind::by(check_progression));
/// Each chord's accidental, blank for a chord with none; left out, none.
pub static ACCIDENTALS: Setting<CheckedDataKind> = Setting::optional(
    generators::ACCIDENTALS,
    labels::MSG_PROGRESSION_ACCIDENTAL_ROW_LABEL,
    CheckedDataKind::by(|value, _| check_row(ACCIDENTAL_VALUES, value)),
);
/// Each chord's inversion, blank for a chord with none; left out, none.
pub static INVERSIONS: Setting<CheckedDataKind> = Setting::optional(
    generators::INVERSIONS,
    labels::MSG_INVERSION_ROW_LABEL,
    CheckedDataKind::by(|value, _| check_row(INVERSION_VALUES, value)),
);
/// Each chord's scale type, blank for a chord with none; left out, none.
pub static SCALES: Setting<CheckedDataKind> = Setting::optional(
    SetSectionWords::SCALES,
    labels::MSG_PROGRESSION_SCALE_ROW_LABEL,
    CheckedDataKind::by(|value, _| check_row(SCALE_VALUES, value)),
);
/// Each chord's quality, blank for a chord with none; left out, none.
pub static QUALITIES: Setting<CheckedDataKind> = Setting::optional(
    generators::QUALITIES,
    labels::MSG_PROGRESSION_QUALITY_ROW_LABEL,
    CheckedDataKind::by(|value, _| check_row(QUALITY_VALUES, value)),
);
/// Each chord's tensions, by name, blank for a chord with none; left out, none.
pub static TENSIONS: Setting<CheckedDataKind> = Setting::optional(
    generators::TENSIONS,
    labels::MSG_PROGRESSION_TENSIONS_ROW_LABEL,
    CheckedDataKind::by(check_tensions_row),
);

/// The progression's chords: a count within its bounds, each a degree within its bounds.
fn check_progression(
    value: &Data,
    _names: Option<&dyn KnownNames>,
) -> Result<(), NearestValueError> {
    let counts = MIN_PROGRESSION_CHORDS as usize..=MAX_PROGRESSION_CHORDS as usize;
    let degrees = MIN_PROGRESSION_DEGREE as i128..=MAX_PROGRESSION_DEGREE as i128;
    let is_degree = |degree: &Data| degree.as_whole().is_some_and(|whole| degrees.contains(&whole));
    let fits = value
        .as_list()
        .is_some_and(|chords| counts.contains(&chords.len()) && chords.iter().all(is_degree));
    refused_unless(fits, errors::ERR_BAD_PROGRESSION_CHORDS, || {
        vec![
            (fill::MOST, MAX_PROGRESSION_CHORDS.into()),
            (fill::LOWEST, MIN_PROGRESSION_DEGREE.into()),
            (fill::HIGHEST, MAX_PROGRESSION_DEGREE.into()),
            (StatementPart::VALUE, TemplateValue::from(value)),
        ]
    })
}

/// A row of the progression: each chord's value blank or one of those the row allows.
fn check_row(allowed: &[Plain], value: &Data) -> Result<(), NearestValueError> {
    let allowed: Vec<Data> = allowed.iter().map(plain_data).collect();
    let fits = value
        .as_list()
        .is_some_and(|values| values.iter().all(|item| item.is_null() || allowed.contains(item)));
    refused_unless(fits, errors::ERR_BAD_PROGRESSION_ROW, || as_value_of(value))
}

/// A chord's tensions: at least one, each a tension known by name, none twice.
fn is_tensions(item: &Data) -> bool {
    let Some(tensions) = item.as_list() else {
        return false;
    };
    let mut seen: Vec<&Data> = Vec::new();
    for tension in tensions {
        let known = tension
            .as_str()
            .is_some_and(|name| file_format::TENSIONS.iter().any(|(known, _)| *known == name));
        if seen.contains(&tension) || !known {
            return false;
        }
        seen.push(tension);
    }
    !tensions.is_empty()
}

/// The tensions row: each chord's value blank or a chord's tensions.
fn check_tensions_row(
    value: &Data,
    _names: Option<&dyn KnownNames>,
) -> Result<(), NearestValueError> {
    let fits = value
        .as_list()
        .is_some_and(|values| values.iter().all(|item| item.is_null() || is_tensions(item)));
    refused_unless(fits, errors::ERR_BAD_PROGRESSION_TENSIONS, || as_value_of(value))
}
/// The chord an Auto chord builds on each note, each shown by its name; from the scale where left out.
pub static AUTO_CHORD: Setting<ChoiceKind<AutoChordKind>> =
    Setting::new(PatternRowWords::CHORD, MSG_CHORD_LABEL, ChoiceKind::named(AUTO_CHORD_NAMES));
/// Whether an Auto chord keeps the note written on top; not where left out.
pub static NOTE_ON_TOP: Setting<FlagKind> =
    Setting::new(generators::NOTE_ON_TOP, MSG_NOTE_ON_TOP_LABEL, FlagKind)
        .defaulting_to(false)
        .error_text(errors::ERR_NOTE_ON_TOP_NOT_TRUE_OR_FALSE);
/// Whether it voices each chord nearest the one before; left out, in Voicing mode alone.
pub(crate) static VOICE_LEADING: Setting<FlagKind> =
    Setting::optional(generators::VOICE_LEADING, MSG_VOICE_LEADING_LABEL, FlagKind)
        .error_text(errors::ERR_VOICE_LEADING_NOT_TRUE_OR_FALSE);
/// The lowest and the highest octave a voiced chord reaches.
pub static LOWEST_OCTAVE: Setting<WholeKind> =
    octave(TrackWords::LOWEST_OCTAVE, labels::MSG_LOWEST_OCTAVE_LABEL, DEFAULT_LOWEST_OCTAVE);
pub static HIGHEST_OCTAVE: Setting<WholeKind> =
    octave(TrackWords::HIGHEST_OCTAVE, labels::MSG_HIGHEST_OCTAVE_LABEL, DEFAULT_HIGHEST_OCTAVE);
/// Whether a voiced chord keeps its root in the bass; not where left out.
pub static ROOT_IN_BASS: Setting<FlagKind> =
    Setting::new(generators::ROOT_IN_BASS, MSG_KEEP_THE_ROOT_IN_THE_BASS_LABEL, FlagKind)
        .defaulting_to(false)
        .error_text(errors::ERR_ROOT_IN_BASS_NOT_TRUE_OR_FALSE);

/// The progression's chords, by degree; the first degree alone where it names none.
pub fn progression_chords(chords: &GeneratorSettings) -> Vec<i64> {
    let written = chords.own(&PROGRESSION).unwrap_or(Data::Null);
    let degrees = written.as_list().unwrap_or(&[]).iter().filter_map(Data::as_whole);
    let degrees: Vec<i64> = degrees.map(|degree| degree as i64).collect();
    if degrees.is_empty() {
        return vec![FIRST_DEGREE];
    }
    degrees
}

/// One value for each of a progression's chords from a row, None where the row leaves a chord out.
fn chord_row(
    chords: &GeneratorSettings,
    row: &Setting<CheckedDataKind>,
    count: usize,
) -> Vec<Option<Data>> {
    let written = chords.own(row).unwrap_or(Data::Null);
    let values = written.as_list().unwrap_or(&[]);
    (0..count).map(|place| values.get(place).filter(|value| !value.is_null()).cloned()).collect()
}

/// Each chord's accidental, by its name; None for a chord with none.
pub fn accidentals(chords: &GeneratorSettings, count: usize) -> Vec<Option<String>> {
    let row = chord_row(chords, &ACCIDENTALS, count);
    row.into_iter().map(|value| value?.as_str().map(str::to_string)).collect()
}

/// Each chord's inversion; None for a chord with none.
pub fn inversions(chords: &GeneratorSettings, count: usize) -> Vec<Option<i64>> {
    let row = chord_row(chords, &INVERSIONS, count);
    row.into_iter().map(|value| value?.as_i64()).collect()
}

/// Each chord's scale type, as written; None for a chord with none.
pub fn scale_names(chords: &GeneratorSettings, count: usize) -> Vec<Option<String>> {
    let row = chord_row(chords, &SCALES, count);
    row.into_iter().map(|value| value.as_ref().map(Data::as_written)).collect()
}

/// Each chord's quality, as written; None for a chord with none.
pub fn qualities(chords: &GeneratorSettings, count: usize) -> Vec<Option<String>> {
    let row = chord_row(chords, &QUALITIES, count);
    row.into_iter().map(|value| value.as_ref().map(Data::as_written)).collect()
}

/// Each chord's tensions, by name; None for a chord with none.
pub fn tensions(chords: &GeneratorSettings, count: usize) -> Vec<Option<Vec<String>>> {
    let row = chord_row(chords, &TENSIONS, count);
    let names = |value: Data| value.as_list().unwrap_or(&[]).iter().map(Data::as_written).collect();
    row.into_iter().map(|value| value.map(names)).collect()
}

/// A progression's row as the file writes it, one value for each chord and nothing for a chord the row leaves out;
/// None where no chord names anything.
pub fn row_data<T>(row: Vec<Option<T>>, value: impl Fn(T) -> Data) -> Option<Data> {
    let is_named = row.iter().any(Option::is_some);
    let values = row.into_iter().map(|each| each.map_or(Data::Null, &value));
    is_named.then(|| Data::List(values.collect()))
}

/// A chord's tensions as the file writes them, a list of names.
pub fn tension_names(tensions: Vec<String>) -> Data {
    Data::List(tensions.into_iter().map(Data::Text).collect())
}

/// Whether it voices each chord nearest the one before: as set, else in Voicing mode alone.
pub fn voices(chords: &GeneratorSettings) -> bool {
    chords.own(&VOICE_LEADING).unwrap_or_else(|| voices_in_its_mode(chords))
}

/// Whether its mode voices each chord nearest the one before where it leaves that out: Voicing alone does.
fn voices_in_its_mode(chords: &GeneratorSettings) -> bool {
    chords.get(&MODE) == ChordsMode::Voicing
}

/// The settings with the lowest and highest octave both left out, to play their defaults, where they cross.
pub(crate) fn leave_out_crossed_voicing(chords: &mut GeneratorSettings) {
    if chords.get(&LOWEST_OCTAVE) > chords.get(&HIGHEST_OCTAVE) {
        chords.unset(&LOWEST_OCTAVE);
        chords.unset(&HIGHEST_OCTAVE);
    }
}

fn plays_a_progression(chords: &GeneratorSettings) -> bool {
    chords.get(&MODE) == ChordsMode::Progression
}

fn follows_a_progression(chords: &GeneratorSettings) -> bool {
    chords.get(&MODE) == ChordsMode::FollowProgression
}

fn builds_auto_chords(chords: &GeneratorSettings) -> bool {
    chords.get(&MODE) == ChordsMode::AutoChord
}

/// The octaves its Lowest may take: up to its Highest, so that the two never cross.
fn lowest_octaves(chords: &GeneratorSettings, _: &GeneratorSettingsContext) -> RangeInclusive<i64> {
    MIN_OCTAVE..=chords.get(&HIGHEST_OCTAVE)
}

/// The octaves its Highest may take: down to its Lowest, so that the two never cross.
fn highest_octaves(
    chords: &GeneratorSettings,
    _: &GeneratorSettingsContext,
) -> RangeInclusive<i64> {
    chords.get(&LOWEST_OCTAVE)..=MAX_OCTAVE
}

/// A Chords' settings in its file's order; its page showing its Mode, then the columns of the modes, each shown only
/// in its mode, and its voicing in every mode.
pub(crate) fn layout() -> ObjectLayout<GeneratorSettings, GeneratorSettingsContext> {
    let voices_left_out = |chords: &GeneratorSettings, _: &GeneratorSettingsContext| {
        PlainValue::Flag(voices_in_its_mode(chords))
    };
    let voicing = vec![
        VOICE_LEADING.id(),
        LOWEST_OCTAVE.id(),
        HIGHEST_OCTAVE.id(),
        ROOT_IN_BASS.id(),
        RESTART.id(),
    ];
    ObjectLayout::filed(vec![
        enabled_entry(),
        ObjectSetting::of(&MODE),
        ObjectSetting::of(&PROGRESSION).when(plays_a_progression),
        ObjectSetting::of(&ACCIDENTALS),
        ObjectSetting::of(&INVERSIONS),
        ObjectSetting::of(&SCALES),
        ObjectSetting::of(&QUALITIES),
        ObjectSetting::of(&TENSIONS),
        every_entry().when(plays_a_progression),
        followed_track_entry(&CHORDS_FROM).when(follows_a_progression),
        ObjectSetting::of(&AUTO_CHORD).when(builds_auto_chords),
        ObjectSetting::of(&NOTE_ON_TOP).when(builds_auto_chords),
        ObjectSetting::of(&VOICE_LEADING).defaulting_by(voices_left_out),
        ObjectSetting::of(&LOWEST_OCTAVE).ranged(lowest_octaves),
        ObjectSetting::of(&HIGHEST_OCTAVE).ranged(highest_octaves),
        ObjectSetting::of(&ROOT_IN_BASS),
        ObjectSetting::of(&RESTART),
    ])
    .with_tab(SettingsTab {
        name: tabs::CHORDS,
        top: vec![MODE.id()],
        columns: vec![
            (Some(MSG_PROGRESSION_HEADING), vec![EVERY.id(), PROGRESSION.id()]),
            (Some(MSG_FOLLOW_HEADING), vec![CHORDS_FROM.id()]),
            (Some(MSG_AUTOCHORD_HEADING), vec![AUTO_CHORD.id(), NOTE_ON_TOP.id()]),
            (Some(MSG_VOICING_HEADING), voicing),
        ],
    })
}
