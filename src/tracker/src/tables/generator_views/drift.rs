// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of a drift: its columns and what each of its settings shows.

use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::file_format;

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
                label: "Every",
                first: Some("1 bar"),
            }),
            SettingView::Number(NumberView {
                setting: GeneratorField::StepsToB,
                label: "Steps to B",
                default: Some(Plain::Whole(16)),
                shown: None,
                zero_shown: None,
            }),
            SettingView::Choice(ChoiceView {
                setting: GeneratorField::DriftPath,
                label: "Direction",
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
