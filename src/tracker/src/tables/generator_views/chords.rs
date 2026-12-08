// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of a chords generator: its columns and what each of its settings shows.

use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::generator_names;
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
            })],
            modes: &[Plain::Text(generator_names::FOLLOW_PROGRESSION)],
            under: false,
        },
        ColumnView {
            heading: Some(chords::MSG_AUTOCHORD_HEADING),
            settings: &[
                SettingView::Choice(ChoiceView {
                    setting: GeneratorField::AutoChord,
                    default: Plain::Text(generator_names::FROM_SCALE),
                }),
                SettingView::Toggle(ToggleView {
                    setting: GeneratorField::NoteOnTop,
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
                    default: false,
                    by_mode: Some(&[(Plain::Text(generator_names::VOICING), true)]),
                }),
                SettingView::Octave(OctaveView {
                    setting: GeneratorField::VoicingLowestOctave,
                    default: 4,
                }),
                SettingView::Octave(OctaveView {
                    setting: GeneratorField::VoicingHighestOctave,
                    default: 6,
                }),
                SettingView::Toggle(ToggleView {
                    setting: GeneratorField::RootInBass,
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
        default: Plain::Text(generator_names::VOICING),
    })),
};
