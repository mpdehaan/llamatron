// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of a hocket: its columns and what each of its settings shows.

use llamatron_names::file_format;

use crate::tables::generator_views::{
    ColumnView, GeneratorView, RestartView, SettingView, TrackView,
};

pub static HOCKET: GeneratorView = GeneratorView {
    sub_mode: None,
    columns: &[ColumnView {
        heading: None,
        settings: &[
            SettingView::Track(TrackView {
                setting: file_format::MatrixSetting::SOURCE,
                label: "Source track",
            }),
            SettingView::Restart(RestartView),
        ],
        modes: &[],
        sub_modes: &[],
        under: false,
    }],
    mode: None,
};
