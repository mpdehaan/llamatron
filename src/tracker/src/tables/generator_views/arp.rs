// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of an arpeggiator: its columns and what each of its settings shows.

use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::{file_format, generator_names};
use llamatron_strings::generator_texts::arp;

use crate::tables::generator_views::{
    ChoiceView, ColumnView, GeneratorView, NumberView, OffsetsView, PageLayout, RestartView,
    SettingView, TimeView,
};

pub static ARP: GeneratorView = GeneratorView {
    page_layout: PageLayout::Rows,
    columns: &[ColumnView {
        heading: Some(arp::MSG_NOTES_HEADING),
        settings: &[
            SettingView::Time(TimeView {
                setting: GeneratorField::ArpStep,
                first: None,
            }),
            SettingView::Choice(ChoiceView {
                setting: GeneratorField::ArpOrder,
                default: Plain::Text(file_format::ChipDirection::UP),
            }),
            SettingView::Number(NumberView {
                setting: GeneratorField::OctaveRange,
                default: Some(Plain::Whole(1)),
                shown: None,
                zero_shown: None,
            }),
            SettingView::Choice(ChoiceView {
                setting: GeneratorField::OctaveJump,
                default: Plain::Text(generator_names::AFTER_CHORD),
            }),
            SettingView::Offsets(OffsetsView {
                label: arp::MSG_OFFSETS_LABEL,
            }),
            SettingView::Restart(RestartView),
        ],
        modes: &[],
        under: false,
    }],
    mode: None,
};
