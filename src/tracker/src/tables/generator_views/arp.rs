// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of an arpeggiator: its columns and what each of its settings shows.

use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::{file_format, generator_names};

use crate::tables::generator_views::{
    ChoiceView, ColumnView, GeneratorView, NumberView, OffsetsView, PageLayout, RestartView,
    SettingView, TimeView,
};

pub static ARP: GeneratorView = GeneratorView {
    page_layout: PageLayout::Rows,
    columns: &[ColumnView {
        heading: Some("Notes"),
        settings: &[
            SettingView::Time(TimeView {
                setting: generator_names::STEP,
                label: "Step",
                first: None,
            }),
            SettingView::Choice(ChoiceView {
                setting: generator_names::ORDER,
                label: "Order",
                choices: &[
                    Plain::Text(file_format::ChipDirection::UP),
                    Plain::Text(file_format::ChipDirection::DOWN),
                    Plain::Text(generator_names::UP_DOWN),
                    Plain::Text(file_format::StrumDirection::DOWN_UP),
                    Plain::Text(file_format::Direction::RANDOM),
                ],
                default: Plain::Text(file_format::ChipDirection::UP),
                names: None,
            }),
            SettingView::Number(NumberView {
                setting: generator_names::OCTAVE_RANGE,
                label: "Octave range",
                default: Some(Plain::Whole(1)),
                shown: None,
                zero_shown: None,
            }),
            SettingView::Choice(ChoiceView {
                setting: generator_names::OCTAVE_JUMP,
                label: "Octave jump",
                choices: &[
                    Plain::Text(generator_names::AFTER_CHORD),
                    Plain::Text(generator_names::AFTER_EACH_NOTE),
                ],
                default: Plain::Text(generator_names::AFTER_CHORD),
                names: Some(&[
                    (Plain::Text(generator_names::AFTER_CHORD), "after chord"),
                    (
                        Plain::Text(generator_names::AFTER_EACH_NOTE),
                        "after each note",
                    ),
                ]),
            }),
            SettingView::Offsets(OffsetsView {
                setting: generator_names::OFFSETS,
                label: "Offsets",
            }),
            SettingView::Restart(RestartView),
        ],
        modes: &[],
        under: false,
    }],
    mode: None,
};
