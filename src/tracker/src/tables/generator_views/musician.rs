// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of a musician: its columns and what each of its settings shows.

use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::{file_format, generator_names};

use crate::tables::generator_views::{
    ChoiceView, ColumnView, GaugeView, GeneratorView, InheritedChoiceView, PageLayout,
    SectionsView, SettingView, TrackView, WhenView,
};

pub static MUSICIAN: GeneratorView = GeneratorView {
    page_layout: PageLayout::Rows,
    columns: &[
        ColumnView {
            heading: Some("Player"),
            settings: &[
                SettingView::Choice(ChoiceView {
                    setting: GeneratorField::Player,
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
                        setting: GeneratorField::ChordsFrom,
                        label: "Chords from",
                    }),
                    when: generator_names::PLAYS_PITCHES,
                }),
                SettingView::Track(TrackView {
                    setting: GeneratorField::TuneFrom,
                    label: "Tune from",
                }),
                SettingView::Choice(ChoiceView {
                    setting: GeneratorField::Activity,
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
            under: false,
        },
        ColumnView {
            heading: Some("Touch"),
            settings: &[
                SettingView::Gauge(GaugeView {
                    setting: GeneratorField::Loudness,
                    label: "Loudness",
                    lowest: -3,
                    highest: 3,
                    default: 0,
                }),
                SettingView::Gauge(GaugeView {
                    setting: GeneratorField::Looseness,
                    label: "Looseness",
                    lowest: 0,
                    highest: 3,
                    default: 0,
                }),
                SettingView::When(WhenView {
                    view: &SettingView::InheritedChoice(InheritedChoiceView {
                        setting: GeneratorField::GivesWay,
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
                    setting: GeneratorField::MusicianAccents,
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
                    setting: GeneratorField::MusicianNotes,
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
                        setting: GeneratorField::Range,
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
            under: false,
        },
        ColumnView {
            heading: None,
            settings: &[SettingView::Sections(SectionsView {
                caption: "Sections",
                plays_label: "Plays",
                played_label: "Played",
                played_choices: &[
                    Plain::Text(generator_names::WHOLE),
                    Plain::Text(generator_names::SOFTER),
                    Plain::Text(generator_names::THINNED),
                    Plain::Text("head only"),
                    Plain::Text(generator_names::MUTED),
                    Plain::Text(generator_names::HITS),
                ],
                plays_default: true,
                played_default: generator_names::WHOLE,
            })],
            modes: &[],
            under: false,
        },
    ],
    mode: None,
};
