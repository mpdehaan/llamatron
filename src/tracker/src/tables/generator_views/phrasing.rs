// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of a phrasing: its columns and what each of its settings shows.

use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_model::objects::generators::names::generator_names;
use llamatron_model::schema::tables::settings::Plain;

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
                default: Plain::Whole(2),
            }),
            SettingView::Choice(ChoiceView {
                setting: GeneratorField::Breath,
                default: Plain::Text(generator_names::QUICK),
            }),
            SettingView::Choice(ChoiceView {
                setting: GeneratorField::RiseAndFall,
                default: Plain::Text("a little"),
            }),
            SettingView::Choice(ChoiceView {
                setting: GeneratorField::NoteJoin,
                default: Plain::Text("as written"),
            }),
        ],
        modes: &[],
        under: false,
    }],
    mode: None,
};
