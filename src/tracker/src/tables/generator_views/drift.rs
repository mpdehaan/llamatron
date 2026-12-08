// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of a drift: its columns and what each of its settings shows.

use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::file_format;
use llamatron_strings::generator_texts::drift;

use crate::tables::generator_views::{
    ChoiceView, ColumnView, DriftValuesView, GeneratorView, NumberView, PageLayout, RestartView,
    SettingView, TimeView,
};

pub static DRIFT: GeneratorView = GeneratorView {
    page_layout: PageLayout::Rows,
    columns: &[ColumnView {
        heading: None,
        settings: &[
            SettingView::Time(TimeView {
                setting: GeneratorField::DriftEvery,
                label: drift::MSG_EVERY_LABEL,
                first: Some(drift::MSG_N_1_BAR_CHOICE),
            }),
            SettingView::Number(NumberView {
                setting: GeneratorField::StepsToB,
                label: drift::MSG_STEPS_TO_B_LABEL,
                default: Some(Plain::Whole(16)),
                shown: None,
                zero_shown: None,
            }),
            SettingView::Choice(ChoiceView {
                setting: GeneratorField::DriftPath,
                label: drift::MSG_DIRECTION_LABEL,
                choices: &[
                    Plain::Text(file_format::Direction::FORWARD),
                    Plain::Text(file_format::ClipSlotSetting::LOOP),
                    Plain::Text(file_format::Direction::PENDULUM),
                    Plain::Text(file_format::Direction::BROWNIAN),
                ],
                default: Plain::Text(file_format::Direction::FORWARD),
                names: None,
            }),
            SettingView::Restart(RestartView),
            SettingView::DriftValues(DriftValuesView),
        ],
        modes: &[],
        under: false,
    }],
    mode: None,
};
