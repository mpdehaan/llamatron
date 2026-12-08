// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of an Accompaniment: its Mode, its columns and what each of its settings shows.

use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_model::schema::tables::settings::{Plain, ACCOMPANIMENT_STYLES};
use llamatron_names::file_format::AccompanimentStyle;
use llamatron_names::{file_format, generator_names};
use llamatron_strings::generator_texts::accompaniment;

use crate::tables::generator_views::{
    ChoiceView, ColumnView, GeneratorView, GuitarBarView, NumberView, PageLayout, RestartView,
    SettingView, ToggleView, TrackView,
};

/// The name each keys/band style shows by.
static STYLE_NAMES: [(Plain, &str); 17] = [
    (
        Plain::Text(AccompanimentStyle::AlbertiBass.word()),
        accompaniment::MSG_ALBERTI_BASS,
    ),
    (
        Plain::Text(AccompanimentStyle::ArpeggioDown.word()),
        accompaniment::MSG_ARPEGGIO_DOWN,
    ),
    (
        Plain::Text(AccompanimentStyle::ArpeggioUp.word()),
        accompaniment::MSG_ARPEGGIO_UP,
    ),
    (
        Plain::Text(AccompanimentStyle::ArpeggioUpAndDown.word()),
        accompaniment::MSG_ARPEGGIO_UP_AND_DOWN,
    ),
    (
        Plain::Text(AccompanimentStyle::QuarterNoteChords.word()),
        accompaniment::MSG_QUARTER_NOTE_CHORDS,
    ),
    (
        Plain::Text(AccompanimentStyle::ShortBeatChords.word()),
        accompaniment::MSG_SHORT_BEAT_CHORDS,
    ),
    (
        Plain::Text(AccompanimentStyle::BoomChick.word()),
        accompaniment::MSG_BOOM_CHICK,
    ),
    (
        Plain::Text(AccompanimentStyle::HammeredEighths.word()),
        accompaniment::MSG_HAMMERED_EIGHTHS,
    ),
    (
        Plain::Text(AccompanimentStyle::OctaveBass.word()),
        accompaniment::MSG_OCTAVE_BASS,
    ),
    (
        Plain::Text(AccompanimentStyle::OomPah.word()),
        accompaniment::MSG_OOM_PAH,
    ),
    (
        Plain::Text(AccompanimentStyle::Ostinato.word()),
        accompaniment::MSG_OSTINATO,
    ),
    (
        Plain::Text(AccompanimentStyle::PumpingEighths.word()),
        accompaniment::MSG_PUMPING_EIGHTHS,
    ),
    (
        Plain::Text(AccompanimentStyle::RockingBrokenChord.word()),
        accompaniment::MSG_ROCKING_BROKEN_CHORD,
    ),
    (
        Plain::Text(AccompanimentStyle::ShellVoicing.word()),
        accompaniment::MSG_SHELL_VOICING,
    ),
    (
        Plain::Text(AccompanimentStyle::Stride.word()),
        accompaniment::MSG_STRIDE,
    ),
    (
        Plain::Text(AccompanimentStyle::TwoFeel.word()),
        accompaniment::MSG_TWO_FEEL,
    ),
    (
        Plain::Text(AccompanimentStyle::WalkingBass.word()),
        accompaniment::MSG_WALKING_BASS,
    ),
];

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
                    label: accompaniment::MSG_STYLE_LABEL,
                    choices: &ACCOMPANIMENT_STYLES,
                    default: Plain::Text(AccompanimentStyle::ShortBeatChords.word()),
                    names: Some(&STYLE_NAMES),
                }),
                SettingView::Track(TrackView {
                    setting: GeneratorField::ChordsFrom,
                    label: accompaniment::MSG_CHORDS_FROM_LABEL,
                }),
            ],
            modes: KEYS_BAND_MODE,
            under: false,
        },
        ColumnView {
            heading: Some(accompaniment::MSG_STRUM_HEADING),
            settings: &[
                SettingView::Choice(ChoiceView {
                    setting: GeneratorField::StrumDirection,
                    label: accompaniment::MSG_DIRECTION_LABEL,
                    choices: &[
                        Plain::Text(file_format::StrumDirection::BY_THE_BEAT),
                        Plain::Text(file_format::ChipDirection::DOWN),
                        Plain::Text(file_format::ChipDirection::UP),
                        Plain::Text(file_format::StrumDirection::DOWN_UP),
                    ],
                    default: Plain::Text(file_format::StrumDirection::BY_THE_BEAT),
                    names: Some(&[
                        (
                            Plain::Text(file_format::StrumDirection::BY_THE_BEAT),
                            accompaniment::MSG_BY_THE_BEAT_NAME,
                        ),
                        (
                            Plain::Text(file_format::ChipDirection::DOWN),
                            file_format::ChipDirection::DOWN,
                        ),
                        (
                            Plain::Text(file_format::ChipDirection::UP),
                            file_format::ChipDirection::UP,
                        ),
                        (
                            Plain::Text(file_format::StrumDirection::DOWN_UP),
                            accompaniment::MSG_DOWN_UP_NAME,
                        ),
                    ]),
                }),
                SettingView::Number(NumberView {
                    setting: GeneratorField::Spread,
                    label: accompaniment::MSG_SPREAD_LABEL,
                    default: Some(Plain::Whole(8)),
                    shown: Some(accompaniment::MSG_NUMBER_MS_SHOWN),
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: GeneratorField::Fade,
                    label: accompaniment::MSG_FADE_LABEL,
                    default: Some(Plain::Whole(20)),
                    shown: None,
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: GeneratorField::LooseTiming,
                    label: accompaniment::MSG_LOOSE_TIMING_LABEL,
                    default: Some(Plain::Whole(10)),
                    shown: None,
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: GeneratorField::Upstroke,
                    label: accompaniment::MSG_UPSTROKE_STRINGS_LABEL,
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
                SettingView::Track(TrackView {
                    setting: GeneratorField::ChordsFrom,
                    label: accompaniment::MSG_CHORDS_FROM_LABEL,
                }),
                SettingView::Toggle(ToggleView {
                    setting: GeneratorField::HoldsShape,
                    label: accompaniment::MSG_SHAPE_CHORDS_LABEL,
                    default: true,
                    by_mode: None,
                }),
                SettingView::Choice(ChoiceView {
                    setting: GeneratorField::Tuning,
                    label: accompaniment::MSG_TUNING_LABEL,
                    choices: &[
                        Plain::Text(file_format::Tuning::STANDARD),
                        Plain::Text(file_format::Tuning::DROP_D),
                        Plain::Text(file_format::Tuning::OPEN_G),
                        Plain::Text(file_format::Tuning::OPEN_D),
                        Plain::Text(file_format::Tuning::DADGAD),
                    ],
                    default: Plain::Text(file_format::Tuning::STANDARD),
                    names: Some(&[
                        (
                            Plain::Text(file_format::Tuning::STANDARD),
                            file_format::Tuning::STANDARD,
                        ),
                        (
                            Plain::Text(file_format::Tuning::DROP_D),
                            accompaniment::MSG_DROP_D_NAME,
                        ),
                        (
                            Plain::Text(file_format::Tuning::OPEN_G),
                            accompaniment::MSG_OPEN_G_NAME,
                        ),
                        (
                            Plain::Text(file_format::Tuning::OPEN_D),
                            accompaniment::MSG_OPEN_D_NAME,
                        ),
                        (
                            Plain::Text(file_format::Tuning::DADGAD),
                            accompaniment::MSG_DADGAD_NAME,
                        ),
                    ]),
                }),
                SettingView::Number(NumberView {
                    setting: GeneratorField::Position,
                    label: accompaniment::MSG_POSITION_LABEL,
                    default: Some(Plain::Whole(0)),
                    shown: Some(accompaniment::MSG_FRET_NUMBER_SHOWN),
                    zero_shown: Some(file_format::PartSetting::OPEN),
                }),
                SettingView::Number(NumberView {
                    setting: GeneratorField::Capo,
                    label: accompaniment::MSG_CAPO_LABEL,
                    default: Some(Plain::Whole(0)),
                    shown: Some(accompaniment::MSG_FRET_NUMBER_SHOWN),
                    zero_shown: Some(accompaniment::MSG_NONE_SHOWN),
                }),
                SettingView::Number(NumberView {
                    setting: GeneratorField::Strings,
                    label: accompaniment::MSG_STRINGS_LABEL,
                    default: Some(Plain::Whole(6)),
                    shown: None,
                    zero_shown: None,
                }),
                SettingView::Choice(ChoiceView {
                    setting: GeneratorField::SingleNotes,
                    label: accompaniment::MSG_SINGLE_NOTES_LABEL,
                    choices: &[
                        Plain::Text(file_format::SingleNotes::LEAVE),
                        Plain::Text(file_format::SingleNotes::POWER_CHORD),
                        Plain::Text(file_format::SingleNotes::SCALE_CHORD),
                        Plain::Text(file_format::Row::OCTAVE),
                        Plain::Text(file_format::SingleNotes::THIRD_ABOVE),
                        Plain::Text(file_format::SingleNotes::DOUBLE_STOP),
                    ],
                    default: Plain::Text(file_format::SingleNotes::LEAVE),
                    names: Some(&[
                        (
                            Plain::Text(file_format::SingleNotes::LEAVE),
                            file_format::SingleNotes::LEAVE,
                        ),
                        (
                            Plain::Text(file_format::SingleNotes::POWER_CHORD),
                            accompaniment::MSG_POWER_CHORD_NAME,
                        ),
                        (
                            Plain::Text(file_format::SingleNotes::SCALE_CHORD),
                            accompaniment::MSG_SCALE_CHORD_NAME,
                        ),
                        (
                            Plain::Text(file_format::Row::OCTAVE),
                            file_format::Row::OCTAVE,
                        ),
                        (
                            Plain::Text(file_format::SingleNotes::THIRD_ABOVE),
                            accompaniment::MSG_THIRD_ABOVE_NAME,
                        ),
                        (
                            Plain::Text(file_format::SingleNotes::DOUBLE_STOP),
                            accompaniment::MSG_DOUBLE_STOP_NAME,
                        ),
                    ]),
                }),
                SettingView::Choice(ChoiceView {
                    setting: GeneratorField::Color,
                    label: accompaniment::MSG_COLOR_LABEL,
                    choices: &[
                        Plain::Text(file_format::ChordColor::AS_WRITTEN),
                        Plain::Text(file_format::ChordColor::ADD_9),
                        Plain::Text(file_format::ChordColor::SUS_2),
                        Plain::Text(file_format::ChordColor::SUS_4),
                        Plain::Text(file_format::ChordColor::NO_THIRD),
                    ],
                    default: Plain::Text(file_format::ChordColor::AS_WRITTEN),
                    names: Some(&[
                        (
                            Plain::Text(file_format::ChordColor::AS_WRITTEN),
                            accompaniment::MSG_AS_WRITTEN_NAME,
                        ),
                        (
                            Plain::Text(file_format::ChordColor::ADD_9),
                            accompaniment::MSG_ADD_9_NAME,
                        ),
                        (
                            Plain::Text(file_format::ChordColor::SUS_2),
                            accompaniment::MSG_SUS_2_NAME,
                        ),
                        (
                            Plain::Text(file_format::ChordColor::SUS_4),
                            accompaniment::MSG_SUS_4_NAME,
                        ),
                        (
                            Plain::Text(file_format::ChordColor::NO_THIRD),
                            accompaniment::MSG_NO_THIRD_NAME,
                        ),
                    ]),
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
                    label: accompaniment::MSG_PLAY_STROKES_LABEL,
                    default: true,
                    by_mode: None,
                }),
                SettingView::GuitarBar(GuitarBarView {
                    label: accompaniment::MSG_BAR_LABEL,
                }),
                SettingView::Toggle(ToggleView {
                    setting: GeneratorField::LetsRing,
                    label: accompaniment::MSG_LET_RING_LABEL,
                    default: false,
                    by_mode: None,
                }),
                SettingView::Number(NumberView {
                    setting: GeneratorField::Spread,
                    label: accompaniment::MSG_SPREAD_LABEL,
                    default: Some(Plain::Whole(8)),
                    shown: Some(accompaniment::MSG_NUMBER_MS_SHOWN),
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: GeneratorField::Fade,
                    label: accompaniment::MSG_FADE_LABEL,
                    default: Some(Plain::Whole(20)),
                    shown: None,
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: GeneratorField::LooseTiming,
                    label: accompaniment::MSG_LOOSE_TIMING_LABEL,
                    default: Some(Plain::Whole(10)),
                    shown: None,
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: GeneratorField::Upstroke,
                    label: accompaniment::MSG_UPSTROKE_STRINGS_LABEL,
                    default: Some(Plain::Whole(4)),
                    shown: None,
                    zero_shown: Some(generator_names::ALL),
                }),
                SettingView::Choice(ChoiceView {
                    setting: GeneratorField::Approach,
                    label: accompaniment::MSG_APPROACH_LABEL,
                    choices: &[
                        Plain::Text(file_format::InstrumentKind::OFF),
                        Plain::Text(file_format::Approach::FROM_BELOW),
                        Plain::Text(file_format::Approach::FROM_ABOVE),
                    ],
                    default: Plain::Text(file_format::InstrumentKind::OFF),
                    names: Some(&[
                        (
                            Plain::Text(file_format::InstrumentKind::OFF),
                            file_format::InstrumentKind::OFF,
                        ),
                        (
                            Plain::Text(file_format::Approach::FROM_BELOW),
                            accompaniment::MSG_FROM_BELOW_NAME,
                        ),
                        (
                            Plain::Text(file_format::Approach::FROM_ABOVE),
                            accompaniment::MSG_FROM_ABOVE_NAME,
                        ),
                    ]),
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
        label: accompaniment::MSG_MODE_LABEL,
        choices: &[
            Plain::Text(generator_names::GUITAR),
            Plain::Text(generator_names::STRUM),
            Plain::Text(generator_names::KEYS_BAND),
        ],
        default: Plain::Text(generator_names::GUITAR),
        names: Some(&[
            (
                Plain::Text(generator_names::GUITAR),
                accompaniment::MSG_GUITAR,
            ),
            (
                Plain::Text(generator_names::STRUM),
                accompaniment::MSG_STRUM,
            ),
            (
                Plain::Text(generator_names::KEYS_BAND),
                accompaniment::MSG_KEYS_BAND,
            ),
        ]),
    })),
};
