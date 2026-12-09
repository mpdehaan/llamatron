// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of an Accompaniment: its Mode, its columns and what each of its settings shows.

use llamatron_model::file::names::file_format;
use llamatron_model::file::names::file_format::AccompanimentStyle;
use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_model::objects::generators::names::generator_names;
use llamatron_model::schema::tables::settings::Plain;
use llamatron_parts::names::file_format::PartSetting;
use llamatron_strings::generator_texts::accompaniment;

use crate::tables::generator_views::{
    ChoiceView, ColumnView, GeneratorView, GuitarBarView, NumberView, PageLayout, RestartView,
    SettingView, ToggleView, TrackView,
};

/// The mode that shows the fretting and the strokes, the one that shows the strum, and the one that shows the
/// keys/band settings.
const GUITAR_MODE: &[Plain] = &[Plain::Text(generator_names::GUITAR)];
const STRUM_MODE: &[Plain] = &[Plain::Text(generator_names::STRUM)];
const KEYS_BAND_MODE: &[Plain] = &[Plain::Text(generator_names::KEYS_BAND)];

pub static ACCOMPANIMENT: GeneratorView = GeneratorView {
    columns: &[
        ColumnView {
            heading: None,
            settings: &[
                SettingView::Choice(ChoiceView {
                    setting: GeneratorField::Style,
                    default: Plain::Text(AccompanimentStyle::ShortBeatChords.word()),
                }),
                SettingView::Track(TrackView { setting: GeneratorField::ChordsFrom }),
            ],
            modes: KEYS_BAND_MODE,
            under: false,
        },
        ColumnView {
            heading: Some(accompaniment::MSG_STRUM_HEADING),
            settings: &[
                SettingView::Choice(ChoiceView {
                    setting: GeneratorField::StrumDirection,
                    default: Plain::Text(file_format::StrumDirection::BY_THE_BEAT),
                }),
                SettingView::Number(NumberView {
                    setting: GeneratorField::Spread,
                    default: Some(Plain::Whole(8)),
                    shown: Some(accompaniment::MSG_NUMBER_MS_SHOWN),
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: GeneratorField::Fade,
                    default: Some(Plain::Whole(20)),
                    shown: None,
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: GeneratorField::LooseTiming,
                    default: Some(Plain::Whole(10)),
                    shown: None,
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: GeneratorField::Upstroke,
                    default: Some(Plain::Whole(4)),
                    shown: None,
                    zero_shown: Some(generator_names::ALL),
                }),
                SettingView::Restart(RestartView),
            ],
            modes: STRUM_MODE,
            under: false,
        },
        ColumnView {
            heading: Some(accompaniment::MSG_FINGERING_HEADING),
            settings: &[
                SettingView::Track(TrackView { setting: GeneratorField::ChordsFrom }),
                SettingView::Toggle(ToggleView {
                    setting: GeneratorField::HoldsShape,
                    default: true,
                    by_mode: None,
                }),
                SettingView::Choice(ChoiceView {
                    setting: GeneratorField::Tuning,
                    default: Plain::Text(file_format::Tuning::STANDARD),
                }),
                SettingView::Number(NumberView {
                    setting: GeneratorField::Position,
                    default: Some(Plain::Whole(0)),
                    shown: Some(accompaniment::MSG_FRET_NUMBER_SHOWN),
                    zero_shown: Some(PartSetting::OPEN),
                }),
                SettingView::Number(NumberView {
                    setting: GeneratorField::Capo,
                    default: Some(Plain::Whole(0)),
                    shown: Some(accompaniment::MSG_FRET_NUMBER_SHOWN),
                    zero_shown: Some(accompaniment::MSG_NONE_SHOWN),
                }),
                SettingView::Number(NumberView {
                    setting: GeneratorField::Strings,
                    default: Some(Plain::Whole(6)),
                    shown: None,
                    zero_shown: None,
                }),
                SettingView::Choice(ChoiceView {
                    setting: GeneratorField::SingleNotes,
                    default: Plain::Text(file_format::SingleNotes::LEAVE),
                }),
                SettingView::Choice(ChoiceView {
                    setting: GeneratorField::Color,
                    default: Plain::Text(file_format::ChordColor::AS_WRITTEN),
                }),
            ],
            modes: GUITAR_MODE,
            under: false,
        },
        ColumnView {
            heading: Some(accompaniment::MSG_STROKES_HEADING),
            settings: &[
                SettingView::Toggle(ToggleView {
                    setting: GeneratorField::Strikes,
                    default: true,
                    by_mode: None,
                }),
                SettingView::GuitarBar(GuitarBarView { label: accompaniment::MSG_BAR_LABEL }),
                SettingView::Toggle(ToggleView {
                    setting: GeneratorField::LetsRing,
                    default: false,
                    by_mode: None,
                }),
                SettingView::Number(NumberView {
                    setting: GeneratorField::Spread,
                    default: Some(Plain::Whole(8)),
                    shown: Some(accompaniment::MSG_NUMBER_MS_SHOWN),
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: GeneratorField::Fade,
                    default: Some(Plain::Whole(20)),
                    shown: None,
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: GeneratorField::LooseTiming,
                    default: Some(Plain::Whole(10)),
                    shown: None,
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: GeneratorField::Upstroke,
                    default: Some(Plain::Whole(4)),
                    shown: None,
                    zero_shown: Some(generator_names::ALL),
                }),
                SettingView::Choice(ChoiceView {
                    setting: GeneratorField::Approach,
                    default: Plain::Text(file_format::InstrumentKind::OFF),
                }),
                SettingView::Restart(RestartView),
            ],
            modes: GUITAR_MODE,
            under: false,
        },
    ],
    page_layout: PageLayout::Columns,
    mode: Some(&SettingView::Choice(ChoiceView {
        setting: GeneratorField::AccompanimentMode,
        default: Plain::Text(generator_names::GUITAR),
    })),
};
