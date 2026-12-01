// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of a chords generator: its columns and what each of its settings shows.

use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::{file_format, words};

use crate::tables::generator_views::{
    ChoiceView, ColumnView, GeneratorView, OctaveView, ProgressionView, RestartView, SettingView,
    TimeView, ToggleView, TrackView,
};

pub static CHORDS: GeneratorView = GeneratorView {
    columns: &[
        ColumnView {
            heading: Some("Progression"),
            settings: &[
                SettingView::Time(TimeView {
                    setting: words::EVERY,
                    label: "Every",
                    first: Some("1 bar"),
                }),
                SettingView::Progression(ProgressionView { label: "Chords" }),
            ],
            modes: &[Plain::Text(words::PROGRESSION)],
            under: false,
        },
        ColumnView {
            heading: Some("Follow"),
            settings: &[SettingView::Track(TrackView {
                setting: words::CHORDS_FROM,
                label: "Chords from",
            })],
            modes: &[Plain::Text(words::FOLLOW_PROGRESSION)],
            under: false,
        },
        ColumnView {
            heading: Some("AutoChord"),
            settings: &[
                SettingView::Choice(ChoiceView {
                    setting: file_format::Row::CHORD,
                    label: "Chord",
                    choices: &[
                        Plain::Text(words::FROM_SCALE),
                        Plain::Text(file_format::Quality::MAJOR),
                        Plain::Text(file_format::NamedProgression::MINOR),
                        Plain::Text(file_format::Quality::AUGMENTED),
                        Plain::Text(file_format::Quality::DIMINISHED),
                        Plain::Text(words::POWER),
                    ],
                    default: Plain::Text(words::FROM_SCALE),
                    names: Some(&[
                        (Plain::Text(words::FROM_SCALE), "From scale"),
                        (Plain::Text(file_format::Quality::MAJOR), "Major"),
                        (Plain::Text(file_format::NamedProgression::MINOR), "Minor"),
                        (Plain::Text(file_format::Quality::AUGMENTED), "Augmented"),
                        (Plain::Text(file_format::Quality::DIMINISHED), "Diminished"),
                        (Plain::Text(words::POWER), "Power"),
                    ]),
                }),
                SettingView::Toggle(ToggleView {
                    setting: words::NOTE_ON_TOP,
                    label: "Note on top",
                    default: false,
                    by_mode: None,
                }),
            ],
            modes: &[Plain::Text(words::AUTO_CHORD)],
            under: false,
        },
        ColumnView {
            heading: Some("Voicing"),
            settings: &[
                SettingView::Toggle(ToggleView {
                    setting: words::VOICE_LEADING,
                    label: "Voice leading",
                    default: false,
                    by_mode: Some(&[(Plain::Text(words::VOICING), true)]),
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
                    setting: words::ROOT_IN_BASS,
                    label: "Keep the root in the bass",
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
        setting: file_format::PartSetting::MODE,
        label: "Mode",
        choices: &[
            Plain::Text(words::VOICING),
            Plain::Text(words::PROGRESSION),
            Plain::Text(words::FOLLOW_PROGRESSION),
            Plain::Text(words::AUTO_CHORD),
        ],
        default: Plain::Text(words::VOICING),
        names: Some(&[
            (Plain::Text(words::VOICING), "Voicing"),
            (Plain::Text(words::PROGRESSION), "Progression"),
            (Plain::Text(words::FOLLOW_PROGRESSION), "Follow Progression"),
            (Plain::Text(words::AUTO_CHORD), "AutoChord"),
        ]),
    })),
};
