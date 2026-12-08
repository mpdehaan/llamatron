// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of a timing: its columns and what each of its settings shows.

use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_model::objects::generators::timing::TimingPart;
use llamatron_model::schema::tables::settings::Plain;
use llamatron_strings::generator_texts::timing;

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
                heading: timing::MSG_RUSH_HEADING,
                settings: &[
                    SettingView::Time(TimeView {
                        setting: GeneratorField::RushStep,
                        label: timing::MSG_RUSH_STEP_LABEL,
                        first: None,
                    }),
                    SettingView::Number(NumberView {
                        setting: GeneratorField::RushAmount,
                        label: timing::MSG_RUSH_AMOUNT_LABEL,
                        default: Some(Plain::Whole(15)),
                        shown: None,
                        zero_shown: None,
                    }),
                    SettingView::Steps(StepsView {
                        part: TimingPart::Rush,
                        label: timing::MSG_RUSH_STEPS_LABEL,
                        row_name: timing::MSG_RUSH_ROW_NAME,
                        note: timing::MSG_A_NOTE_STARTING_ON_A_STEP_THAT_IS_ON_PLAYS_EARLY_NOTE,
                    }),
                ],
            }),
            SettingView::Section(SectionView {
                heading: timing::MSG_DRAG_HEADING,
                settings: &[
                    SettingView::Time(TimeView {
                        setting: GeneratorField::DragStep,
                        label: timing::MSG_DRAG_STEP_LABEL,
                        first: None,
                    }),
                    SettingView::Number(NumberView {
                        setting: GeneratorField::DragAmount,
                        label: timing::MSG_DRAG_AMOUNT_LABEL,
                        default: Some(Plain::Whole(20)),
                        shown: None,
                        zero_shown: None,
                    }),
                    SettingView::Steps(StepsView {
                        part: TimingPart::Drag,
                        label: timing::MSG_DRAG_STEPS_LABEL,
                        row_name: timing::MSG_DRAG_ROW_NAME,
                        note: timing::MSG_A_NOTE_STARTING_ON_A_STEP_THAT_IS_ON_PLAYS_LATE_NOTE,
                    }),
                ],
            }),
            SettingView::Section(SectionView {
                heading: timing::MSG_SHORTEN_HEADING,
                settings: &[
                    SettingView::Time(TimeView {
                        setting: GeneratorField::ShortenStep,
                        label: timing::MSG_SHORTEN_STEP_LABEL,
                        first: None,
                    }),
                    SettingView::Number(NumberView {
                        setting: GeneratorField::ShortenAmount,
                        label: timing::MSG_SHORTEN_AMOUNT_LABEL,
                        default: Some(Plain::Whole(70)),
                        shown: None,
                        zero_shown: None,
                    }),
                    SettingView::Steps(StepsView {
                        part: TimingPart::Shorten,
                        label: timing::MSG_SHORTEN_STEPS_LABEL,
                        row_name: timing::MSG_SHORTEN_ROW_NAME,
                        note: timing::MSG_A_NOTE_STARTING_ON_A_STEP_THAT_IS_ON_PLAYS_SHORT_NOTE,
                    }),
                ],
            }),
            SettingView::Section(SectionView {
                heading: timing::MSG_GLIDE_HEADING,
                settings: &[
                    SettingView::Time(TimeView {
                        setting: GeneratorField::GlideStep,
                        label: timing::MSG_GLIDE_STEP_LABEL,
                        first: None,
                    }),
                    SettingView::Choice(ChoiceView {
                        setting: GeneratorField::GlideAmount,
                        label: timing::MSG_GLIDE_AMOUNT_LABEL,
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
                        part: TimingPart::Glide,
                        label: timing::MSG_GLIDE_STEPS_LABEL,
                        row_name: timing::MSG_GLIDE_ROW_NAME,
                        note: timing::MSG_A_NOTE_STARTING_ON_A_STEP_THAT_IS_ON_GLIDES_INTO_THE_NEXT_NOTE_NOTE,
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
