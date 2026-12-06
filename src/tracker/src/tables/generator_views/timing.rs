// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of a timing: its columns and what each of its settings shows.

use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::{file_format, generator_names};

use crate::tables::generator_views::{
    ChoiceView, ColumnView, GeneratorView, NumberView, PageLayout, RestartView, SectionView,
    SettingView, StepsView, TimeView,
};

pub static TIMING: GeneratorView = GeneratorView {
    page_layout: PageLayout::Rows,
    columns: &[ColumnView {
        heading: None,
        settings: &[
            SettingView::Section(SectionView {
                heading: "Rush",
                settings: &[
                    SettingView::Time(TimeView {
                        setting: generator_names::RUSH_STEP,
                        label: "Rush step",
                        first: None,
                    }),
                    SettingView::Number(NumberView {
                        setting: generator_names::RUSH_AMOUNT,
                        label: "Rush amount",
                        default: Some(Plain::Whole(15)),
                        shown: None,
                        zero_shown: None,
                    }),
                    SettingView::Steps(StepsView {
                        setting: generator_names::RUSH_STEPS,
                        row: generator_names::RUSH,
                        label: "Rush steps",
                        row_name: "Rush",
                        note: "a note starting on a step that is on plays early",
                    }),
                ],
            }),
            SettingView::Section(SectionView {
                heading: "Drag",
                settings: &[
                    SettingView::Time(TimeView {
                        setting: generator_names::DRAG_STEP,
                        label: "Drag step",
                        first: None,
                    }),
                    SettingView::Number(NumberView {
                        setting: generator_names::DRAG_AMOUNT,
                        label: "Drag amount",
                        default: Some(Plain::Whole(20)),
                        shown: None,
                        zero_shown: None,
                    }),
                    SettingView::Steps(StepsView {
                        setting: generator_names::DRAG_STEPS,
                        row: generator_names::DRAG,
                        label: "Drag steps",
                        row_name: "Drag",
                        note: "a note starting on a step that is on plays late",
                    }),
                ],
            }),
            SettingView::Section(SectionView {
                heading: "Shorten",
                settings: &[
                    SettingView::Time(TimeView {
                        setting: generator_names::SHORTEN_STEP,
                        label: "Shorten step",
                        first: None,
                    }),
                    SettingView::Number(NumberView {
                        setting: generator_names::SHORTEN_AMOUNT,
                        label: "Shorten amount",
                        default: Some(Plain::Whole(70)),
                        shown: None,
                        zero_shown: None,
                    }),
                    SettingView::Steps(StepsView {
                        setting: generator_names::SHORTEN_STEPS,
                        row: generator_names::SHORTEN,
                        label: "Shorten steps",
                        row_name: "Shorten",
                        note: "a note starting on a step that is on plays short",
                    }),
                ],
            }),
            SettingView::Section(SectionView {
                heading: "Glide",
                settings: &[
                    SettingView::Time(TimeView {
                        setting: generator_names::GLIDE_STEP,
                        label: "Glide step",
                        first: None,
                    }),
                    SettingView::Choice(ChoiceView {
                        setting: generator_names::GLIDE_AMOUNT,
                        label: "Glide amount",
                        choices: &[
                            Plain::Text("1/256"),
                            Plain::Text("1/128"),
                            Plain::Text("1/64"),
                            Plain::Text("1/32"),
                            Plain::Text("1/16"),
                        ],
                        default: Plain::Text("1/128"),
                        names: None,
                    }),
                    SettingView::Steps(StepsView {
                        setting: generator_names::GLIDE_STEPS,
                        row: file_format::Row::GLIDE,
                        label: "Glide steps",
                        row_name: "Glide",
                        note: "a note starting on a step that is on glides into the next note",
                    }),
                ],
            }),
            SettingView::Restart(RestartView),
        ],
        modes: &[],
        under: false,
    }],
    mode: None,
};
