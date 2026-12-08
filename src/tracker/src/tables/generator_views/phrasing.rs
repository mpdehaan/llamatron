// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of a phrasing: its columns and what each of its settings shows.

use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::{file_format, generator_names};
use llamatron_strings::generator_texts::phrasing;

use crate::tables::generator_views::{
    ChoiceView, ColumnView, GeneratorView, PageLayout, SettingView,
};

pub static PHRASING: GeneratorView = GeneratorView {
    page_layout: PageLayout::Rows,
    columns: &[ColumnView {
        heading: None,
        settings: &[
            SettingView::Choice(ChoiceView {
                setting: GeneratorField::LineBars,
                label: phrasing::MSG_LINE_LABEL,
                choices: &[Plain::Whole(1), Plain::Whole(2), Plain::Whole(4)],
                default: Plain::Whole(2),
                names: Some(&[
                    (Plain::Whole(1), phrasing::MSG_N_1_BAR_NAME),
                    (Plain::Whole(2), phrasing::MSG_N_2_BARS_NAME),
                    (Plain::Whole(4), phrasing::MSG_N_4_BARS_NAME),
                ]),
            }),
            SettingView::Choice(ChoiceView {
                setting: GeneratorField::Breath,
                label: phrasing::MSG_BREATH_LABEL,
                choices: &[
                    Plain::Text(file_format::MatrixSource::NONE),
                    Plain::Text(generator_names::QUICK),
                    Plain::Text(generator_names::DEEP),
                ],
                default: Plain::Text(generator_names::QUICK),
                names: None,
            }),
            SettingView::Choice(ChoiceView {
                setting: GeneratorField::RiseAndFall,
                label: phrasing::MSG_RISE_AND_FALL_LABEL,
                choices: &[
                    Plain::Text(file_format::MatrixSource::NONE),
                    Plain::Text("a little"),
                    Plain::Text("a lot"),
                ],
                default: Plain::Text("a little"),
                names: None,
            }),
            SettingView::Choice(ChoiceView {
                setting: GeneratorField::NoteJoin,
                label: phrasing::MSG_NOTES_LABEL,
                choices: &[
                    Plain::Text(generator_names::CHOPPY),
                    Plain::Text("as written"),
                    Plain::Text(generator_names::FLOWING),
                ],
                default: Plain::Text("as written"),
                names: None,
            }),
        ],
        modes: &[],
        under: false,
    }],
    mode: None,
};
