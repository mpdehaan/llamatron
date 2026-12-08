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
                label: arp::MSG_STEP_LABEL,
                first: None,
            }),
            SettingView::Choice(ChoiceView {
                setting: GeneratorField::ArpOrder,
                label: arp::MSG_ORDER_LABEL,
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
                setting: GeneratorField::OctaveRange,
                label: arp::MSG_OCTAVE_RANGE_LABEL,
                default: Some(Plain::Whole(1)),
                shown: None,
                zero_shown: None,
            }),
            SettingView::Choice(ChoiceView {
                setting: GeneratorField::OctaveJump,
                label: arp::MSG_OCTAVE_JUMP_LABEL,
                choices: &[
                    Plain::Text(generator_names::AFTER_CHORD),
                    Plain::Text(generator_names::AFTER_EACH_NOTE),
                ],
                default: Plain::Text(generator_names::AFTER_CHORD),
                names: Some(&[
                    (
                        Plain::Text(generator_names::AFTER_CHORD),
                        arp::MSG_AFTER_CHORD_NAME,
                    ),
                    (
                        Plain::Text(generator_names::AFTER_EACH_NOTE),
                        arp::MSG_AFTER_EACH_NOTE_NAME,
                    ),
                ]),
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
