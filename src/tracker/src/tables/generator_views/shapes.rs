// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of the shapes: its columns and what each of its settings shows.

use llamatron_names::{file_format, generator_names};

use crate::tables::generator_views::{
    ColumnView, GeneratorView, NumberView, PageLayout, RestartView, SettingView, ShapeView,
};

pub static SHAPES: GeneratorView = GeneratorView {
    page_layout: PageLayout::Rows,
    columns: &[ColumnView {
        heading: None,
        settings: &[
            SettingView::Shape(ShapeView {
                shape: file_format::Shape::DENSITY,
            }),
            SettingView::Shape(ShapeView {
                shape: file_format::Shape::SWELL,
            }),
            SettingView::Number(NumberView {
                setting: generator_names::SWELL_ACCENT,
                label: "Swell accent",
                default: None,
                shown: None,
                zero_shown: None,
            }),
            SettingView::Shape(ShapeView {
                shape: file_format::Shape::ARTICULATE,
            }),
            SettingView::Restart(RestartView),
        ],
        modes: &[],
        under: false,
    }],
    mode: None,
};
