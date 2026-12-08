// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of a hocket: its columns and what each of its settings shows.

use llamatron_model::objects::generators::field::GeneratorField;

use crate::tables::generator_views::{
    ColumnView, GeneratorView, PageLayout, RestartView, SettingView, TrackView,
};

pub static HOCKET: GeneratorView = GeneratorView {
    page_layout: PageLayout::Rows,
    columns: &[ColumnView {
        heading: None,
        settings: &[
            SettingView::Track(TrackView {
                setting: GeneratorField::HocketSource,
                label: "Source track",
            }),
            SettingView::Restart(RestartView),
        ],
        modes: &[],
        under: false,
    }],
    mode: None,
};
