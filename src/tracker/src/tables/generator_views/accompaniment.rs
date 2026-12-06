// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of an Accompaniment: its Mode, the Guitar mode its guitar mode offers, its columns and what each of its
//! settings shows.

use llamatron_model::schema::tables::settings::{Plain, ACCOMPANIMENT_STYLES};
use llamatron_names::file_format::AccompanimentStyle;
use llamatron_names::{file_format, generator_names};
use llamatron_strings::generator_texts::accompaniment;

use crate::tables::generator_views::{
    ChoiceView, ColumnView, GeneratorView, GuitarBarView, NumberView, RestartView, SettingView,
    SubModeView, ToggleView, TrackView,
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
        Plain::Text(AccompanimentStyle::BalladQuarterChords.word()),
        accompaniment::MSG_BALLAD_QUARTER_CHORDS,
    ),
    (
        Plain::Text(AccompanimentStyle::BlockChords.word()),
        accompaniment::MSG_BLOCK_CHORDS,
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

/// The modes that show the guitar's settings, and the one that shows the keys/band settings.
const GUITAR_MODE: &[Plain] = &[Plain::Text(generator_names::GUITAR)];
const KEYS_BAND_MODE: &[Plain] = &[Plain::Text(generator_names::KEYS_BAND)];

pub static ACCOMPANIMENT: GeneratorView = GeneratorView {
    sub_mode: Some(&SubModeView {
        view: SettingView::Choice(ChoiceView {
            setting: file_format::AccompanimentSetting::GUITAR_MODE,
            label: accompaniment::MSG_GUITAR_MODE_LABEL,
            choices: &[
                Plain::Text(generator_names::GUITAR),
                Plain::Text(generator_names::STRUM),
            ],
            default: Plain::Text(generator_names::GUITAR),
            names: Some(&[
                (Plain::Text(generator_names::GUITAR), "Guitar"),
                (Plain::Text(generator_names::STRUM), "Strum"),
            ]),
        }),
        modes: GUITAR_MODE,
    }),
    columns: &[
        ColumnView {
            heading: None,
            settings: &[
                SettingView::Choice(ChoiceView {
                    setting: file_format::AccompanimentSetting::STYLE,
                    label: accompaniment::MSG_STYLE_LABEL,
                    choices: &ACCOMPANIMENT_STYLES,
                    default: Plain::Text(AccompanimentStyle::BlockChords.word()),
                    names: Some(&STYLE_NAMES),
                }),
                SettingView::Track(TrackView {
                    setting: generator_names::CHORDS_FROM,
                    label: accompaniment::MSG_CHORDS_FROM_LABEL,
                }),
            ],
            modes: KEYS_BAND_MODE,
            sub_modes: &[],
            under: false,
        },
        ColumnView {
            heading: Some("Strum"),
            settings: &[
                SettingView::Choice(ChoiceView {
                    setting: file_format::ClipSlotSetting::DIRECTION,
                    label: "Direction",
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
                            "by the beat",
                        ),
                        (
                            Plain::Text(file_format::ChipDirection::DOWN),
                            file_format::ChipDirection::DOWN,
                        ),
                        (
                            Plain::Text(file_format::ChipDirection::UP),
                            file_format::ChipDirection::UP,
                        ),
                        (Plain::Text(file_format::StrumDirection::DOWN_UP), "down up"),
                    ]),
                }),
                SettingView::Number(NumberView {
                    setting: file_format::AccompanimentSetting::SPREAD,
                    label: "Spread",
                    default: Some(Plain::Whole(8)),
                    shown: Some("{number} ms"),
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: file_format::AccompanimentSetting::FADE,
                    label: "Fade",
                    default: Some(Plain::Whole(20)),
                    shown: None,
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: file_format::AccompanimentSetting::LOOSE_TIMING,
                    label: "Loose timing",
                    default: Some(Plain::Whole(10)),
                    shown: None,
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: file_format::AccompanimentSetting::UPSTROKE,
                    label: "Upstroke strings",
                    default: Some(Plain::Whole(4)),
                    shown: None,
                    zero_shown: Some(generator_names::ALL),
                }),
            ],
            modes: GUITAR_MODE,
            sub_modes: &[Plain::Text(generator_names::STRUM)],
            under: false,
        },
        ColumnView {
            heading: Some("Left Hand"),
            settings: &[
                SettingView::Toggle(ToggleView {
                    setting: file_format::LfoSetting::SHAPE,
                    label: "Shape chords",
                    default: true,
                    by_mode: None,
                }),
                SettingView::Choice(ChoiceView {
                    setting: file_format::PartSetting::TUNING,
                    label: "Tuning",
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
                        (Plain::Text(file_format::Tuning::DROP_D), "drop D"),
                        (Plain::Text(file_format::Tuning::OPEN_G), "open G"),
                        (Plain::Text(file_format::Tuning::OPEN_D), "open D"),
                        (Plain::Text(file_format::Tuning::DADGAD), "DADGAD"),
                    ]),
                }),
                SettingView::Number(NumberView {
                    setting: file_format::AccompanimentSetting::POSITION,
                    label: "Position",
                    default: Some(Plain::Whole(0)),
                    shown: Some("fret {number}"),
                    zero_shown: Some(file_format::PartSetting::OPEN),
                }),
                SettingView::Number(NumberView {
                    setting: file_format::AccompanimentSetting::CAPO,
                    label: "Capo",
                    default: Some(Plain::Whole(0)),
                    shown: Some("fret {number}"),
                    zero_shown: Some("(none)"),
                }),
                SettingView::Number(NumberView {
                    setting: file_format::AccompanimentSetting::STRINGS,
                    label: "Strings",
                    default: Some(Plain::Whole(6)),
                    shown: None,
                    zero_shown: None,
                }),
                SettingView::Choice(ChoiceView {
                    setting: file_format::AccompanimentSetting::SINGLE_NOTES,
                    label: "Single notes",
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
                            "power chord",
                        ),
                        (
                            Plain::Text(file_format::SingleNotes::SCALE_CHORD),
                            "scale chord",
                        ),
                        (
                            Plain::Text(file_format::Row::OCTAVE),
                            file_format::Row::OCTAVE,
                        ),
                        (
                            Plain::Text(file_format::SingleNotes::THIRD_ABOVE),
                            "third above",
                        ),
                        (
                            Plain::Text(file_format::SingleNotes::DOUBLE_STOP),
                            "double stop",
                        ),
                    ]),
                }),
                SettingView::Choice(ChoiceView {
                    setting: file_format::AccompanimentSetting::COLOR,
                    label: "Color",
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
                            "as written",
                        ),
                        (Plain::Text(file_format::ChordColor::ADD_9), "add 9"),
                        (Plain::Text(file_format::ChordColor::SUS_2), "sus 2"),
                        (Plain::Text(file_format::ChordColor::SUS_4), "sus 4"),
                        (Plain::Text(file_format::ChordColor::NO_THIRD), "no third"),
                    ]),
                }),
            ],
            modes: GUITAR_MODE,
            sub_modes: &[Plain::Text(generator_names::GUITAR)],
            under: false,
        },
        ColumnView {
            heading: Some("Right Hand"),
            settings: &[
                SettingView::Toggle(ToggleView {
                    setting: file_format::AccompanimentSetting::STROKES,
                    label: "Play strokes",
                    default: true,
                    by_mode: None,
                }),
                SettingView::GuitarBar(GuitarBarView { label: "Bar" }),
                SettingView::Toggle(ToggleView {
                    setting: file_format::AccompanimentSetting::LET_RING,
                    label: "Let ring",
                    default: false,
                    by_mode: None,
                }),
                SettingView::Number(NumberView {
                    setting: file_format::AccompanimentSetting::SPREAD,
                    label: "Spread",
                    default: Some(Plain::Whole(8)),
                    shown: Some("{number} ms"),
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: file_format::AccompanimentSetting::FADE,
                    label: "Fade",
                    default: Some(Plain::Whole(20)),
                    shown: None,
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: file_format::AccompanimentSetting::LOOSE_TIMING,
                    label: "Loose timing",
                    default: Some(Plain::Whole(10)),
                    shown: None,
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: file_format::AccompanimentSetting::UPSTROKE,
                    label: "Upstroke strings",
                    default: Some(Plain::Whole(4)),
                    shown: None,
                    zero_shown: Some(generator_names::ALL),
                }),
                SettingView::Choice(ChoiceView {
                    setting: file_format::AccompanimentSetting::APPROACH,
                    label: "Approach",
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
                        (Plain::Text(file_format::Approach::FROM_BELOW), "from below"),
                        (Plain::Text(file_format::Approach::FROM_ABOVE), "from above"),
                    ]),
                }),
            ],
            modes: GUITAR_MODE,
            sub_modes: &[Plain::Text(generator_names::GUITAR)],
            under: false,
        },
        ColumnView {
            heading: None,
            settings: &[SettingView::Restart(RestartView)],
            modes: GUITAR_MODE,
            sub_modes: &[],
            under: true,
        },
    ],
    mode: Some(&SettingView::Choice(ChoiceView {
        setting: file_format::AccompanimentSetting::MODE,
        label: accompaniment::MSG_MODE_LABEL,
        choices: &[
            Plain::Text(generator_names::GUITAR),
            Plain::Text(generator_names::KEYS_BAND),
        ],
        default: Plain::Text(generator_names::GUITAR),
        names: Some(&[
            (
                Plain::Text(generator_names::GUITAR),
                accompaniment::MSG_GUITAR,
            ),
            (
                Plain::Text(generator_names::KEYS_BAND),
                accompaniment::MSG_KEYS_BAND,
            ),
        ]),
    })),
};
