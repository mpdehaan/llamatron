// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page of a phrasing: its columns and what each of its settings shows.

use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::{file_format, words};

use crate::tables::generator_views::{ChoiceView, ColumnView, GeneratorView, SettingView};

pub static PHRASING: GeneratorView = GeneratorView {
    columns: &[ColumnView {
        heading: None,
        settings: &[
            SettingView::Choice(ChoiceView {
                setting: words::LINE_BARS,
                label: "Line",
                choices: &[Plain::Whole(1), Plain::Whole(2), Plain::Whole(4)],
                default: Plain::Whole(2),
                names: Some(&[
                    (Plain::Whole(1), "1 bar"),
                    (Plain::Whole(2), "2 bars"),
                    (Plain::Whole(4), "4 bars"),
                ]),
            }),
            SettingView::Choice(ChoiceView {
                setting: words::BREATH,
                label: "Breath",
                choices: &[
                    Plain::Text(file_format::MatrixSource::NONE),
                    Plain::Text(words::QUICK),
                    Plain::Text(words::DEEP),
                ],
                default: Plain::Text(words::QUICK),
                names: None,
            }),
            SettingView::Choice(ChoiceView {
                setting: words::RISE_AND_FALL,
                label: "Rise and fall",
                choices: &[
                    Plain::Text(file_format::MatrixSource::NONE),
                    Plain::Text("a little"),
                    Plain::Text("a lot"),
                ],
                default: Plain::Text("a little"),
                names: None,
            }),
            SettingView::Choice(ChoiceView {
                setting: file_format::SetlistSetting::NOTES,
                label: "Notes",
                choices: &[
                    Plain::Text(words::CHOPPY),
                    Plain::Text("as written"),
                    Plain::Text(words::FLOWING),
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
