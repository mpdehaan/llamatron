// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chords generator's settings, each declared once and reached through its declaration (`chords.get(&MODE)`): its
//! Mode, and the chord its Auto chord builds; and its layout, in its file's order.

use llamatron_core::editing::column::PlacedColumn;
use llamatron_core::editing::described::{HasSettings, ObjectLayout, ObjectSetting, SettingsTab};
use llamatron_core::editing::kinds::choice::{ChoiceKind, NamedWords};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::word::{ClosedSet, DescribedSet};
use llamatron_strings::errors;

use crate::constants::tabs;
use crate::file::constants::file_format::{ChordQualityWords, PatternRowWords};
use crate::objects::generators::constants::generators;
use crate::objects::generators::{
    enabled_entry, followed_track_entry, GeneratorSettings, GeneratorSettingsContext, CHORDS_FROM,
    ENABLED, FOLLOW_BY,
};

pub const MSG_FOLLOW_PROGRESSION_SAID: &str = "Moves the clip to the chords of another track.";
pub const MSG_AUTOCHORD_SAID: &str = "Turns single notes into chords.";
pub const MSG_TAB_LABEL: &str = "Chords";
pub const MSG_FOLLOW_HEADING: &str = "Follow";
pub const MSG_CHORDS_FROM_LABEL: &str = "Chords from";
pub const MSG_AUTOCHORD_HEADING: &str = "AutoChord";
pub const MSG_CHORD_LABEL: &str = "Chord";
pub const MSG_NOTE_ON_TOP_LABEL: &str = "Note on top";
pub const MSG_MODE_LABEL: &str = "Mode";
pub const MSG_FROM_SCALE_NAME: &str = "Triad from scale";
pub const MSG_MAJOR_NAME: &str = "Major";
pub const MSG_MINOR_NAME: &str = "Minor";
pub const MSG_AUGMENTED_NAME: &str = "Augmented";
pub const MSG_DIMINISHED_NAME: &str = "Diminished";
pub const MSG_POWER_NAME: &str = "Power";
pub const MSG_AUTOCHORD_NAME: &str = "AutoChord";
pub const MSG_FOLLOW_PROGRESSION_NAME: &str = "Follow Progression";

/// What a Chords generator does to a clip's notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChordsMode {
    FollowProgression,
    AutoChord,
}

impl ClosedSet for ChordsMode {
    const ALL: &'static [ChordsMode] = &[ChordsMode::FollowProgression, ChordsMode::AutoChord];
    const WORDS: &'static [&'static str] =
        &[generators::FOLLOW_PROGRESSION, generators::AUTO_CHORD];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

impl DescribedSet for ChordsMode {
    fn description(self) -> &'static str {
        match self {
            ChordsMode::FollowProgression => MSG_FOLLOW_PROGRESSION_SAID,
            ChordsMode::AutoChord => MSG_AUTOCHORD_SAID,
        }
    }
}

/// Each mode's word and the name a page shows it by, in the order a page lists them, by name.
static MODE_NAMES: &[(&str, &str)] = &[
    (generators::AUTO_CHORD, MSG_AUTOCHORD_NAME),
    (generators::FOLLOW_PROGRESSION, MSG_FOLLOW_PROGRESSION_NAME),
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

/// What it does to a clip's notes, each shown by its name; AutoChord where left out.
pub static MODE: Setting<ChoiceKind<ChordsMode, NamedWords>> =
    Setting::new(generators::MODE, MSG_MODE_LABEL, ChoiceKind::only_named(MODE_NAMES))
        .defaulting_to(ChordsMode::AutoChord);
/// The chord an Auto chord builds on each note, each shown by its name; from the scale where left out.
pub static AUTO_CHORD: Setting<ChoiceKind<AutoChordKind>> =
    Setting::new(PatternRowWords::CHORD, MSG_CHORD_LABEL, ChoiceKind::named(AUTO_CHORD_NAMES));
/// Whether an Auto chord has the note written on top; not where left out.
pub static NOTE_ON_TOP: Setting<FlagKind> =
    Setting::new(generators::NOTE_ON_TOP, MSG_NOTE_ON_TOP_LABEL, FlagKind)
        .defaulting_to(false)
        .error_text(errors::ERR_NOTE_ON_TOP_NOT_TRUE_OR_FALSE);

fn follows_a_progression(chords: &GeneratorSettings) -> bool {
    chords.get(&MODE) == ChordsMode::FollowProgression
}

fn builds_auto_chords(chords: &GeneratorSettings) -> bool {
    chords.get(&MODE) == ChordsMode::AutoChord
}

pub(crate) fn layout() -> ObjectLayout<GeneratorSettings, GeneratorSettingsContext> {
    let following = vec![CHORDS_FROM.id(), FOLLOW_BY.id()];
    let building = vec![AUTO_CHORD.id(), NOTE_ON_TOP.id()];
    ObjectLayout::filed(vec![
        enabled_entry(),
        ObjectSetting::of(&MODE).described_by::<ChordsMode>(),
        followed_track_entry(&CHORDS_FROM).when(follows_a_progression),
        ObjectSetting::of(&FOLLOW_BY).when(follows_a_progression),
        ObjectSetting::of(&AUTO_CHORD).when(builds_auto_chords),
        ObjectSetting::of(&NOTE_ON_TOP).when(builds_auto_chords),
    ])
    .with_tab(SettingsTab {
        switch: Some(&ENABLED),
        top: vec![MODE.id()],
        column_choice: Some(MODE.id()),
        column_groups: vec![
            vec![PlacedColumn::from_heading(MSG_FOLLOW_HEADING, following)],
            vec![PlacedColumn::from_heading(MSG_AUTOCHORD_HEADING, building)],
        ],
        ..SettingsTab::new(tabs::CHORDS, Vec::new())
    })
}
