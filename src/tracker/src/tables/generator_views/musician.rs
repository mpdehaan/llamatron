// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of a musician: its columns and what each of its settings shows.

use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::{file_format, generator_names};
use llamatron_strings::generator_texts::musician;

use crate::tables::generator_views::{
    ChoiceView, ColumnView, GaugeView, GeneratorView, InheritedChoiceView, PageLayout,
    SectionsView, SettingView, TrackView, WhenView,
};

pub static MUSICIAN: GeneratorView = GeneratorView {
    page_layout: PageLayout::Rows,
    columns: &[
        ColumnView {
            heading: Some(musician::MSG_PLAYER_HEADING),
            settings: &[
                SettingView::Choice(ChoiceView {
                    setting: GeneratorField::Player,
                    label: musician::MSG_INSTRUMENT_LABEL,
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
                        label: musician::MSG_CHORDS_FROM_LABEL,
                    }),
                    when: generator_names::PLAYS_PITCHES,
                }),
                SettingView::Track(TrackView {
                    setting: GeneratorField::TuneFrom,
                    label: musician::MSG_TUNE_FROM_LABEL,
                }),
                SettingView::Choice(ChoiceView {
                    setting: GeneratorField::Activity,
                    label: musician::MSG_ACTIVITY_LABEL,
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
            heading: Some(musician::MSG_TOUCH_HEADING),
            settings: &[
                SettingView::Gauge(GaugeView {
                    setting: GeneratorField::Loudness,
                    label: musician::MSG_LOUDNESS_LABEL,
                    lowest: -3,
                    highest: 3,
                    default: 0,
                }),
                SettingView::Gauge(GaugeView {
                    setting: GeneratorField::Looseness,
                    label: musician::MSG_LOOSENESS_LABEL,
                    lowest: 0,
                    highest: 3,
                    default: 0,
                }),
                SettingView::When(WhenView {
                    view: &SettingView::InheritedChoice(InheritedChoiceView {
                        setting: GeneratorField::GivesWay,
                        label: musician::MSG_GIVES_WAY_LABEL,
                        choices: &[
                            Plain::Text(file_format::MatrixSource::NONE),
                            Plain::Text(generator_names::SOME),
                            Plain::Text(generator_names::OFTEN),
                            Plain::Text("plays in the gaps"),
                        ],
                        inherited_choice: musician::MSG_INSTRUMENT_CHOICE,
                        inherited_shown: musician::MSG_VALUE_FROM_INSTRUMENT_SHOWN,
                        inherited_what: musician::MSG_FROM_INSTRUMENT_WHAT,
                    }),
                    when: generator_names::NAMES_A_TUNE,
                }),
                SettingView::Choice(ChoiceView {
                    setting: GeneratorField::MusicianAccents,
                    label: musician::MSG_ACCENTS_LABEL,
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
                    label: musician::MSG_NOTES_LABEL,
                    choices: &[
                        Plain::Text("as written"),
                        Plain::Text(file_format::ReadyBar::HELD),
                        Plain::Text(file_format::Noise::SHORT),
                    ],
                    inherited_choice: musician::MSG_INSTRUMENT_CHOICE,
                    inherited_shown: musician::MSG_VALUE_FROM_INSTRUMENT_SHOWN,
                    inherited_what: musician::MSG_FROM_INSTRUMENT_WHAT,
                }),
                SettingView::When(WhenView {
                    view: &SettingView::Choice(ChoiceView {
                        setting: GeneratorField::Range,
                        label: musician::MSG_RANGE_LABEL,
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
                caption: musician::MSG_SECTIONS_CAPTION,
                plays_label: musician::MSG_PLAYS_LABEL,
                played_label: musician::MSG_PLAYED_LABEL,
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
