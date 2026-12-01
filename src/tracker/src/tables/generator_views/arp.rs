// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of an arpeggiator: its columns and what each of its settings shows.

use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::{file_format, words};

use crate::tables::generator_views::{
    ChoiceView, ColumnView, GeneratorView, NumberView, OffsetsView, RestartView, SettingView,
    TimeView,
};

pub static ARP: GeneratorView = GeneratorView {
    columns: &[ColumnView {
        heading: Some("Notes"),
        settings: &[
            SettingView::Time(TimeView {
                setting: words::STEP,
                label: "Step",
                first: None,
            }),
            SettingView::Choice(ChoiceView {
                setting: words::ORDER,
                label: "Order",
                choices: &[
                    Plain::Text(file_format::ChipDirection::UP),
                    Plain::Text(file_format::ChipDirection::DOWN),
                    Plain::Text(words::UP_DOWN),
                    Plain::Text(file_format::StrumDirection::DOWN_UP),
                    Plain::Text(file_format::Direction::RANDOM),
                ],
                default: Plain::Text(file_format::ChipDirection::UP),
                names: None,
            }),
            SettingView::Number(NumberView {
                setting: words::OCTAVE_RANGE,
                label: "Octave range",
                default: Some(Plain::Whole(1)),
                shown: None,
                zero_shown: None,
            }),
            SettingView::Choice(ChoiceView {
                setting: words::OCTAVE_JUMP,
                label: "Octave jump",
                choices: &[
                    Plain::Text(words::AFTER_CHORD),
                    Plain::Text(words::AFTER_EACH_NOTE),
                ],
                default: Plain::Text(words::AFTER_CHORD),
                names: Some(&[
                    (Plain::Text(words::AFTER_CHORD), "after chord"),
                    (Plain::Text(words::AFTER_EACH_NOTE), "after each note"),
                ]),
            }),
            SettingView::Offsets(OffsetsView {
                setting: words::OFFSETS,
                label: "Offsets",
            }),
            SettingView::Restart(RestartView),
        ],
        modes: &[],
        under: false,
    }],
    mode: None,
};
