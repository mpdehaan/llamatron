// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of a chords generator: its columns and what each of its settings shows.

use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::{file_format, generator_names};
use llamatron_strings::generator_texts::chords;

use crate::tables::generator_views::{
    ChoiceView, ColumnView, GeneratorView, OctaveView, PageLayout, ProgressionView, RestartView,
    SettingView, TimeView, ToggleView, TrackView,
};

pub static CHORDS: GeneratorView = GeneratorView {
    page_layout: PageLayout::Rows,
    columns: &[
        ColumnView {
            heading: Some(chords::MSG_PROGRESSION_HEADING),
            settings: &[
                SettingView::Time(TimeView {
                    setting: GeneratorField::ChordsEvery,
                    label: chords::MSG_EVERY_LABEL,
                    first: Some(chords::MSG_N_1_BAR_CHOICE),
                }),
                SettingView::Progression(ProgressionView {
                    label: chords::MSG_LABEL,
                }),
            ],
            modes: &[Plain::Text(generator_names::PROGRESSION)],
            under: false,
        },
        ColumnView {
            heading: Some(chords::MSG_FOLLOW_HEADING),
            settings: &[SettingView::Track(TrackView {
                setting: GeneratorField::ChordsFrom,
                label: chords::MSG_CHORDS_FROM_LABEL,
            })],
            modes: &[Plain::Text(generator_names::FOLLOW_PROGRESSION)],
            under: false,
        },
        ColumnView {
            heading: Some(chords::MSG_AUTOCHORD_HEADING),
            settings: &[
                SettingView::Choice(ChoiceView {
                    setting: GeneratorField::AutoChord,
                    label: chords::MSG_CHORD_LABEL,
                    choices: &[
                        Plain::Text(generator_names::FROM_SCALE),
                        Plain::Text(file_format::Quality::MAJOR),
                        Plain::Text(file_format::NamedProgression::MINOR),
                        Plain::Text(file_format::Quality::AUGMENTED),
                        Plain::Text(file_format::Quality::DIMINISHED),
                        Plain::Text(generator_names::POWER),
                    ],
                    default: Plain::Text(generator_names::FROM_SCALE),
                    names: Some(&[
                        (
                            Plain::Text(generator_names::FROM_SCALE),
                            chords::MSG_FROM_SCALE_NAME,
                        ),
                        (
                            Plain::Text(file_format::Quality::MAJOR),
                            chords::MSG_MAJOR_NAME,
                        ),
                        (
                            Plain::Text(file_format::NamedProgression::MINOR),
                            chords::MSG_MINOR_NAME,
                        ),
                        (
                            Plain::Text(file_format::Quality::AUGMENTED),
                            chords::MSG_AUGMENTED_NAME,
                        ),
                        (
                            Plain::Text(file_format::Quality::DIMINISHED),
                            chords::MSG_DIMINISHED_NAME,
                        ),
                        (Plain::Text(generator_names::POWER), chords::MSG_POWER_NAME),
                    ]),
                }),
                SettingView::Toggle(ToggleView {
                    setting: GeneratorField::NoteOnTop,
                    label: chords::MSG_NOTE_ON_TOP_LABEL,
                    default: false,
                    by_mode: None,
                }),
            ],
            modes: &[Plain::Text(generator_names::AUTO_CHORD)],
            under: false,
        },
        ColumnView {
            heading: Some(chords::MSG_VOICING_HEADING),
            settings: &[
                SettingView::Toggle(ToggleView {
                    setting: GeneratorField::VoiceLeading,
                    label: chords::MSG_VOICE_LEADING_LABEL,
                    default: false,
                    by_mode: Some(&[(Plain::Text(generator_names::VOICING), true)]),
                }),
                SettingView::Octave(OctaveView {
                    setting: GeneratorField::VoicingLowestOctave,
                    label: chords::MSG_LOWEST_OCTAVE_LABEL,
                    default: 4,
                }),
                SettingView::Octave(OctaveView {
                    setting: GeneratorField::VoicingHighestOctave,
                    label: chords::MSG_HIGHEST_OCTAVE_LABEL,
                    default: 6,
                }),
                SettingView::Toggle(ToggleView {
                    setting: GeneratorField::RootInBass,
                    label: chords::MSG_KEEP_THE_ROOT_IN_THE_BASS_LABEL,
                    default: false,
                    by_mode: None,
                }),
                SettingView::Restart(RestartView),
            ],
            modes: &[],
            under: false,
        },
    ],
    mode: Some(&SettingView::Choice(ChoiceView {
        setting: GeneratorField::ChordsMode,
        label: chords::MSG_MODE_LABEL,
        choices: &[
            Plain::Text(generator_names::VOICING),
            Plain::Text(generator_names::PROGRESSION),
            Plain::Text(generator_names::FOLLOW_PROGRESSION),
            Plain::Text(generator_names::AUTO_CHORD),
        ],
        default: Plain::Text(generator_names::VOICING),
        names: Some(&[
            (
                Plain::Text(generator_names::VOICING),
                chords::MSG_VOICING_NAME,
            ),
            (
                Plain::Text(generator_names::PROGRESSION),
                chords::MSG_PROGRESSION_NAME,
            ),
            (
                Plain::Text(generator_names::FOLLOW_PROGRESSION),
                chords::MSG_FOLLOW_PROGRESSION_NAME,
            ),
            (
                Plain::Text(generator_names::AUTO_CHORD),
                chords::MSG_AUTOCHORD_NAME,
            ),
        ]),
    })),
};
