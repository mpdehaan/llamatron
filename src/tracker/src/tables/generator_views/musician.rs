// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of a musician: its columns and what each of its settings shows.

use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::{file_format, generator_names, spec};

use crate::tables::generator_views::{
    ChoiceView, ColumnView, GaugeView, GeneratorView, InheritedChoiceView, SectionsView,
    SettingView, TrackView, WhenView,
};

pub static MUSICIAN: GeneratorView = GeneratorView {
    sub_mode: None,
    columns: &[
        ColumnView {
            heading: Some("Player"),
            settings: &[
                SettingView::Choice(ChoiceView {
                    setting: file_format::TrackSetting::INSTRUMENT,
                    label: "Instrument",
                    choices: &[
                        Plain::Text("rhythm guitarist"),
                        Plain::Text(generator_names::BASSIST),
                        Plain::Text(generator_names::DRUMMER),
                        Plain::Text("backing piano"),
                        Plain::Text("backing organ"),
                        Plain::Text("backing synth"),
                        Plain::Text("lead guitarist"),
                        Plain::Text("lead organ"),
                        Plain::Text("lead piano"),
                        Plain::Text("lead synth"),
                        Plain::Text("answering player"),
                        Plain::Text("backup singers"),
                        Plain::Text("horn section"),
                        Plain::Text("string section"),
                        Plain::Text(generator_names::PERCUSSIONIST),
                    ],
                    default: Plain::Text("rhythm guitarist"),
                    names: None,
                }),
                SettingView::When(WhenView {
                    view: &SettingView::Track(TrackView {
                        setting: generator_names::CHORDS_FROM,
                        label: "Chords from",
                    }),
                    when: generator_names::PLAYS_PITCHES,
                }),
                SettingView::Track(TrackView {
                    setting: generator_names::TUNE_FROM,
                    label: "Tune from",
                }),
                SettingView::Choice(ChoiceView {
                    setting: generator_names::ACTIVITY,
                    label: "Activity",
                    choices: &[
                        Plain::Text(generator_names::SPARSE),
                        Plain::Text(generator_names::LIGHT),
                        Plain::Text("as written"),
                        Plain::Text(generator_names::BUSY),
                        Plain::Text("very busy"),
                    ],
                    default: Plain::Text("as written"),
                    names: None,
                }),
            ],
            modes: &[],
            sub_modes: &[],
            under: false,
        },
        ColumnView {
            heading: Some("Touch"),
            settings: &[
                SettingView::Gauge(GaugeView {
                    setting: generator_names::LOUDNESS,
                    label: "Loudness",
                    lowest: -3,
                    highest: 3,
                    default: 0,
                }),
                SettingView::Gauge(GaugeView {
                    setting: generator_names::LOOSENESS,
                    label: "Looseness",
                    lowest: 0,
                    highest: 3,
                    default: 0,
                }),
                SettingView::When(WhenView {
                    view: &SettingView::InheritedChoice(InheritedChoiceView {
                        setting: generator_names::GIVES_WAY,
                        label: "Gives way",
                        choices: &[
                            Plain::Text(file_format::MatrixSource::NONE),
                            Plain::Text(generator_names::SOME),
                            Plain::Text(generator_names::OFTEN),
                            Plain::Text("plays in the gaps"),
                        ],
                        inherited_choice: "(instrument)",
                        inherited_shown: "{value} (from instrument)",
                        inherited_what: "from instrument",
                    }),
                    when: generator_names::NAMES_A_TUNE,
                }),
                SettingView::Choice(ChoiceView {
                    setting: file_format::AccompanimentSetting::ACCENTS,
                    label: "Accents",
                    choices: &[
                        Plain::Text(file_format::MatrixSource::NONE),
                        Plain::Text(generator_names::DOWNBEAT),
                        Plain::Text(file_format::ReadyBar::BACKBEAT),
                        Plain::Text(generator_names::OFFBEATS),
                    ],
                    default: Plain::Text(file_format::MatrixSource::NONE),
                    names: None,
                }),
                SettingView::InheritedChoice(InheritedChoiceView {
                    setting: file_format::SetlistSetting::NOTES,
                    label: "Notes",
                    choices: &[
                        Plain::Text("as written"),
                        Plain::Text(file_format::ReadyBar::HELD),
                        Plain::Text(file_format::Noise::SHORT),
                    ],
                    inherited_choice: "(instrument)",
                    inherited_shown: "{value} (from instrument)",
                    inherited_what: "from instrument",
                }),
                SettingView::When(WhenView {
                    view: &SettingView::Choice(ChoiceView {
                        setting: spec::RANGE,
                        label: "Range",
                        choices: &[
                            Plain::Text(file_format::FilterMode::LOW),
                            Plain::Text("as written"),
                            Plain::Text(file_format::FilterMode::HIGH),
                        ],
                        default: Plain::Text("as written"),
                        names: None,
                    }),
                    when: generator_names::PLAYS_PITCHES,
                }),
            ],
            modes: &[],
            sub_modes: &[],
            under: false,
        },
        ColumnView {
            heading: None,
            settings: &[SettingView::Sections(SectionsView {
                caption: "Sections",
                plays: generator_names::PLAYS,
                plays_label: "Plays",
                played: generator_names::PLAYED,
                played_label: "Played",
                played_choices: &[
                    Plain::Text(generator_names::WHOLE),
                    Plain::Text(generator_names::SOFTER),
                    Plain::Text(generator_names::THINNED),
                    Plain::Text("head only"),
                    Plain::Text(generator_names::MUTED),
                    Plain::Text(generator_names::HITS),
                ],
                defaults: &[
                    (generator_names::PLAYS, Plain::Flag(true)),
                    (generator_names::PLAYED, Plain::Text(generator_names::WHOLE)),
                ],
            })],
            modes: &[],
            sub_modes: &[],
            under: false,
        },
    ],
    mode: None,
};
