// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chords generator's settings, each declared once and reached through its declaration (`chords.get(&MODE)`): its
//! Mode, the chord its Auto chord builds, and how it voices its chords; and its layout, in its file's order. What reads
//! more than one setting stays a function here: whether it voices its chords, and a voicing whose octaves cross left out
//! as it is read.

use std::ops::RangeInclusive;

use llamatron_core::editing::column::PlacedColumn;
use llamatron_core::editing::described::{HasSettings, ObjectLayout, ObjectSetting, SettingsTab};
use llamatron_core::editing::kinds::choice::{ChoiceKind, NamedWords};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::word::{ClosedSet, DescribedSet};
use llamatron_strings::{errors, labels};

use crate::constants::tabs;
use crate::file::constants::file_format::{ChordQualityWords, PatternRowWords};
use crate::kinds::octave::octave;
use crate::objects::generators::constants::generators;
use crate::objects::generators::{
    enabled_entry, followed_track_entry, GeneratorSettings, GeneratorSettingsContext, CHORDS_FROM,
    ENABLED, FOLLOW_BY,
};
use crate::values::note::{MAX_OCTAVE, MIN_OCTAVE};

pub const MSG_VOICING_SAID: &str = "Inverts chords for smaller jumps between them.";
pub const MSG_FOLLOW_PROGRESSION_SAID: &str = "Moves the clip to the chords of another track.";
pub const MSG_AUTOCHORD_SAID: &str = "Turns single notes into chords.";
pub const MSG_TAB_LABEL: &str = "Chords";
pub const MSG_FOLLOW_HEADING: &str = "Follow";
pub const MSG_CHORDS_FROM_LABEL: &str = "Chords from";
pub const MSG_AUTOCHORD_HEADING: &str = "AutoChord";
pub const MSG_CHORD_LABEL: &str = "Chord";
pub const MSG_NOTE_ON_TOP_LABEL: &str = "Note on top";
pub const MSG_VOICING_HEADING: &str = "Voicing";
pub const MSG_VOICE_LEADING_LABEL: &str = "Voice leading";
pub const MSG_KEEP_THE_ROOT_IN_THE_BASS_LABEL: &str = "Keep the root in the bass";
pub const MSG_MODE_LABEL: &str = "Mode";
pub const MSG_FROM_SCALE_NAME: &str = "Triad from scale";
pub const MSG_MAJOR_NAME: &str = "Major";
pub const MSG_MINOR_NAME: &str = "Minor";
pub const MSG_AUGMENTED_NAME: &str = "Augmented";
pub const MSG_DIMINISHED_NAME: &str = "Diminished";
pub const MSG_POWER_NAME: &str = "Power";
pub const MSG_VOICING_NAME: &str = "Voicing";
pub const MSG_AUTOCHORD_NAME: &str = "AutoChord";
pub const MSG_FOLLOW_PROGRESSION_NAME: &str = "Follow Progression";

/// The octaves a Chords voices its chords between where it names none: from 4 to 6.
const DEFAULT_LOWEST_OCTAVE: i64 = 4;
const DEFAULT_HIGHEST_OCTAVE: i64 = 6;

/// What a Chords generator does to a clip's notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChordsMode {
    Voicing,
    FollowProgression,
    AutoChord,
}

impl ClosedSet for ChordsMode {
    const ALL: &'static [ChordsMode] =
        &[ChordsMode::Voicing, ChordsMode::FollowProgression, ChordsMode::AutoChord];
    const WORDS: &'static [&'static str] =
        &[generators::VOICING, generators::FOLLOW_PROGRESSION, generators::AUTO_CHORD];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

impl DescribedSet for ChordsMode {
    fn description(self) -> &'static str {
        match self {
            ChordsMode::Voicing => MSG_VOICING_SAID,
            ChordsMode::FollowProgression => MSG_FOLLOW_PROGRESSION_SAID,
            ChordsMode::AutoChord => MSG_AUTOCHORD_SAID,
        }
    }
}

/// Each mode's word and the name a page shows it by, in the order a page lists them, by name.
static MODE_NAMES: &[(&str, &str)] = &[
    (generators::AUTO_CHORD, MSG_AUTOCHORD_NAME),
    (generators::FOLLOW_PROGRESSION, MSG_FOLLOW_PROGRESSION_NAME),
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
        ChordQualityWords::MINOR,
        ChordQualityWords::AUGMENTED,
        ChordQualityWords::DIMINISHED,
        generators::POWER,
    ];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// Each Auto chord's word and the name a page shows it by.
static AUTO_CHORD_NAMES: &[(&str, &str)] = &[
    (generators::FROM_SCALE, MSG_FROM_SCALE_NAME),
    (ChordQualityWords::MAJOR, MSG_MAJOR_NAME),
    (ChordQualityWords::MINOR, MSG_MINOR_NAME),
    (ChordQualityWords::AUGMENTED, MSG_AUGMENTED_NAME),
    (ChordQualityWords::DIMINISHED, MSG_DIMINISHED_NAME),
    (generators::POWER, MSG_POWER_NAME),
];

/// What it does to a clip's notes, each shown by its name; voicing where left out.
pub static MODE: Setting<ChoiceKind<ChordsMode, NamedWords>> =
    Setting::new(generators::MODE, MSG_MODE_LABEL, ChoiceKind::only_named(MODE_NAMES))
        .defaulting_to(ChordsMode::Voicing);
/// The chord an Auto chord builds on each note, each shown by its name; from the scale where left out.
pub static AUTO_CHORD: Setting<ChoiceKind<AutoChordKind>> =
    Setting::new(PatternRowWords::CHORD, MSG_CHORD_LABEL, ChoiceKind::named(AUTO_CHORD_NAMES));
/// Whether an Auto chord has the note written on top; not where left out.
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
    octave(generators::LOWEST_OCTAVE, labels::MSG_LOWEST_OCTAVE_LABEL, DEFAULT_LOWEST_OCTAVE);
pub static HIGHEST_OCTAVE: Setting<WholeKind> =
    octave(generators::HIGHEST_OCTAVE, labels::MSG_HIGHEST_OCTAVE_LABEL, DEFAULT_HIGHEST_OCTAVE);
/// Whether a voiced chord has its root in the bass; not where left out.
pub static ROOT_IN_BASS: Setting<FlagKind> =
    Setting::new(generators::ROOT_IN_BASS, MSG_KEEP_THE_ROOT_IN_THE_BASS_LABEL, FlagKind)
        .defaulting_to(false)
        .error_text(errors::ERR_ROOT_IN_BASS_NOT_TRUE_OR_FALSE);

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

pub(crate) fn layout() -> ObjectLayout<GeneratorSettings, GeneratorSettingsContext> {
    let voices_left_out = |chords: &GeneratorSettings, _: &GeneratorSettingsContext| {
        PlainValue::Flag(voices_in_its_mode(chords))
    };
    let voicing =
        vec![VOICE_LEADING.id(), LOWEST_OCTAVE.id(), HIGHEST_OCTAVE.id(), ROOT_IN_BASS.id()];
    let following = vec![CHORDS_FROM.id(), FOLLOW_BY.id()];
    let building = vec![AUTO_CHORD.id(), NOTE_ON_TOP.id()];
    ObjectLayout::filed(vec![
        enabled_entry(),
        ObjectSetting::of(&MODE).described_by::<ChordsMode>(),
        followed_track_entry(&CHORDS_FROM).when(follows_a_progression),
        ObjectSetting::of(&FOLLOW_BY).when(follows_a_progression),
        ObjectSetting::of(&AUTO_CHORD).when(builds_auto_chords),
        ObjectSetting::of(&NOTE_ON_TOP).when(builds_auto_chords),
        ObjectSetting::of(&VOICE_LEADING).defaulting_by(voices_left_out),
        ObjectSetting::of(&LOWEST_OCTAVE).ranged(lowest_octaves),
        ObjectSetting::of(&HIGHEST_OCTAVE).ranged(highest_octaves),
        ObjectSetting::of(&ROOT_IN_BASS),
    ])
    .with_tab(SettingsTab {
        switch: Some(&ENABLED),
        top: vec![MODE.id()],
        column_choice: Some(MODE.id()),
        column_groups: vec![
            vec![PlacedColumn::from_heading(MSG_VOICING_HEADING, voicing)],
            vec![PlacedColumn::from_heading(MSG_FOLLOW_HEADING, following)],
            vec![PlacedColumn::from_heading(MSG_AUTOCHORD_HEADING, building)],
        ],
        ..SettingsTab::new(tabs::CHORDS, Vec::new())
    })
}
