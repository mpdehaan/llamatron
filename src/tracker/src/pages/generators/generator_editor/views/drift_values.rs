// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A drift's table of values, a row a value with a cell for each of its two versions, which shows no field of its
//! own.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::file_format::DRIFT_VERSIONS;
use llamatron_names::file_format;
use llamatron_strings::{labels, legends, marks};

use crate::document::settings::named_in;
use crate::fields::field::Field;
use crate::pages::generators::generator_editor::views::View;
use crate::pages::generators::generator_editor::writing::data_text;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::tables::generator_views::DriftValuesView;

/// The values a drift moves between, in the order of its rows.
const VALUES: [&str; 8] = [
    file_format::TrackSetting::VELOCITY,
    file_format::Row::PROBABILITY,
    file_format::Row::DEGREE,
    file_format::DriftValue::DEGREE_RANDOM,
    file_format::SongSetting::SCALE,
    file_format::DriftValue::SCALE_PROBABILITY,
    file_format::ScaleSetting::ROOT,
    file_format::DriftValue::ROOT_PROBABILITY,
];

/// Whether a drift's value is a scale or a root, chosen by name, rather than a number.
fn is_chosen_by_name(value: &str) -> bool {
    value == file_format::SongSetting::SCALE || value == file_format::ScaleSetting::ROOT
}

/// A version's cell of a value's row: the scale or root it names, or none, chosen in a picker; or its number, typed.
fn cell(made: &GeneratorFieldBuilder<'_>, label: &str, setting: &str) -> Field {
    let written = made.stored_value(setting);
    let shown = written.map_or(marks::MSG_NONE_SHOWN.to_string(), data_text);
    let field = Field::custom(label, &shown).with_adjust();
    field.with_picker()
}

/// A version's cell of a value's row that holds a number, typed, 0 where none is written.
fn number_cell(made: &GeneratorFieldBuilder<'_>, label: &str, setting: &str) -> Field {
    let written = made.stored_value(setting).and_then(Data::as_whole);
    let number = written.unwrap_or(0);
    let field = Field::custom(label, &number.to_string()).with_adjust();
    field.with_enter(legends::What::EDIT)
}

/// A value's row: a cell for each of the drift's two versions, each writing the version's setting of the value.
fn row(made: &GeneratorFieldBuilder<'_>, value: &str) -> Field {
    let label = named_in(labels::MSG_DRIFT_VALUE_LABELS, value);
    let mut cells = Vec::new();
    for version in DRIFT_VERSIONS {
        let setting = format!("{version}_{value}");
        let made_cell = if is_chosen_by_name(value) {
            cell(made, &label, &setting)
        } else {
            number_cell(made, &label, &setting)
        };
        cells.push(
            made_cell
                .with_clear(legends::What::CLEAR)
                .for_setting(&setting),
        );
    }
    Field::cells(&label, cells).with_steppable_cells()
}

impl View for DriftValuesView {
    fn fields(&'static self, made: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let mut rows = Vec::new();
        for value in VALUES {
            rows.push(row(made, value));
        }
        rows
    }

    fn answers_its_field(&self) -> bool {
        false
    }
}
