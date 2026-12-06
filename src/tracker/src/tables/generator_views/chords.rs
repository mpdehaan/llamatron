// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of a chords generator: its columns and what each of its settings shows.

use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::{file_format, generator_names};

use crate::tables::generator_views::{
    ChoiceView, ColumnView, GeneratorView, OctaveView, ProgressionView, RestartView, SettingView,
    TimeView, ToggleView, TrackView,
};

pub static CHORDS: GeneratorView = GeneratorView {
    sub_mode: None,
    columns: &[
        ColumnView {
            heading: Some("Progression"),
            settings: &[
                SettingView::Time(TimeView {
                    setting: generator_names::EVERY,
                    label: "Every",
                    first: Some("1 bar"),
                }),
                SettingView::Progression(ProgressionView { label: "Chords" }),
            ],
            modes: &[Plain::Text(generator_names::PROGRESSION)],
            sub_modes: &[],
            under: false,
        },
        ColumnView {
            heading: Some("Follow"),
            settings: &[SettingView::Track(TrackView {
                setting: generator_names::CHORDS_FROM,
                label: "Chords from",
            })],
            modes: &[Plain::Text(generator_names::FOLLOW_PROGRESSION)],
            sub_modes: &[],
            under: false,
        },
        ColumnView {
            heading: Some("AutoChord"),
            settings: &[
                SettingView::Choice(ChoiceView {
                    setting: file_format::Row::CHORD,
                    label: "Chord",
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
                        (Plain::Text(generator_names::FROM_SCALE), "From scale"),
                        (Plain::Text(file_format::Quality::MAJOR), "Major"),
                        (Plain::Text(file_format::NamedProgression::MINOR), "Minor"),
                        (Plain::Text(file_format::Quality::AUGMENTED), "Augmented"),
                        (Plain::Text(file_format::Quality::DIMINISHED), "Diminished"),
                        (Plain::Text(generator_names::POWER), "Power"),
                    ]),
                }),
                SettingView::Toggle(ToggleView {
                    setting: generator_names::NOTE_ON_TOP,
                    label: "Note on top",
                    default: false,
                    by_mode: None,
                }),
            ],
            modes: &[Plain::Text(generator_names::AUTO_CHORD)],
            sub_modes: &[],
            under: false,
        },
        ColumnView {
            heading: Some("Voicing"),
            settings: &[
                SettingView::Toggle(ToggleView {
                    setting: generator_names::VOICE_LEADING,
                    label: "Voice leading",
                    default: false,
                    by_mode: Some(&[(Plain::Text(generator_names::VOICING), true)]),
                }),
                SettingView::Octave(OctaveView {
                    setting: file_format::TrackSetting::LOWEST_OCTAVE,
                    label: "Lowest octave",
                    default: 4,
                }),
                SettingView::Octave(OctaveView {
                    setting: file_format::TrackSetting::HIGHEST_OCTAVE,
                    label: "Highest octave",
                    default: 6,
                }),
                SettingView::Toggle(ToggleView {
                    setting: generator_names::ROOT_IN_BASS,
                    label: "Keep the root in the bass",
                    default: false,
                    by_mode: None,
                }),
                SettingView::Restart(RestartView),
            ],
            modes: &[],
            sub_modes: &[],
            under: false,
        },
    ],
    mode: Some(&SettingView::Choice(ChoiceView {
        setting: file_format::PartSetting::MODE,
        label: "Mode",
        choices: &[
            Plain::Text(generator_names::VOICING),
            Plain::Text(generator_names::PROGRESSION),
            Plain::Text(generator_names::FOLLOW_PROGRESSION),
            Plain::Text(generator_names::AUTO_CHORD),
        ],
        default: Plain::Text(generator_names::VOICING),
        names: Some(&[
            (Plain::Text(generator_names::VOICING), "Voicing"),
            (Plain::Text(generator_names::PROGRESSION), "Progression"),
            (
                Plain::Text(generator_names::FOLLOW_PROGRESSION),
                "Follow Progression",
            ),
            (Plain::Text(generator_names::AUTO_CHORD), "AutoChord"),
        ]),
    })),
};
