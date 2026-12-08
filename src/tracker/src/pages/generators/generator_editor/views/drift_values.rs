// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The table of a drift's values, with a column for each of its two versions.

use llamatron_model::file::data::Data;
use llamatron_model::values::tables::note::ROOT_NAMES;
use llamatron_names::file_format::{Section, DRIFT_VERSIONS};
use llamatron_names::{file_format, fill};
use llamatron_strings::{labels, legends, marks, messages, named};

use crate::document::settings::{named_in, sorted_names};
use crate::fields::field::{Edit, Field, Steps};
use crate::fields::question::Question;
use crate::page_core::app::App;
use crate::pages::generators::generator_editor::views::View;
use crate::pages::generators::generator_editor::writing::setting_limits;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::tables::generator_views::DriftValuesView;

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

const NO_NAME: &str = "";

#[derive(Clone)]
struct DriftCell {
    generator_ref: GeneratorRef,
    value: &'static str,
    setting: String,
    label: String,
}

impl DriftCell {
    fn is_chosen_by_name(&self) -> bool {
        self.value == file_format::SongSetting::SCALE
            || self.value == file_format::ScaleSetting::ROOT
    }

    /// The value as the generator holds it.
    fn stored(&self, app: &App) -> Option<Data> {
        self.generator_ref
            .stored_named(&app.document, &self.setting)
    }

    /// Stores a value in the generator.
    fn write(&self, app: &mut App, value: Option<Data>) {
        self.generator_ref.write_named(app, &self.setting, value);
    }

    fn name(&self, app: &App) -> String {
        let written = self.stored(app);
        let name = written.as_ref().and_then(Data::as_str);
        name.unwrap_or(NO_NAME).to_string()
    }

    fn number(&self, app: &App) -> i64 {
        let written = self.stored(app);
        written.as_ref().and_then(Data::as_i64).unwrap_or(0)
    }

    fn names(&self, app: &App) -> Vec<String> {
        let mut names = vec![NO_NAME.to_string()];
        if self.value == file_format::ScaleSetting::ROOT {
            names.extend(ROOT_NAMES.iter().map(|name| name.to_string()));
            return names;
        }
        let mut scales = Vec::new();
        for (name, _) in app.document.setlist().items(Section::SCALES) {
            scales.push(name.clone());
        }
        names.extend(sorted_names(&scales));
        names
    }

    fn name_question(&self, app: &App) -> Question {
        let names = self.names(app);
        let mut options = names.clone();
        options[0] = marks::MSG_NONE_SHOWN.to_string();
        Question::choice_starting_at(&self.label, options, names, &self.name(app))
    }

    fn number_question(&self, app: &App, kind: &str) -> Question {
        let (lowest, highest) = setting_limits(kind, &self.setting);
        let words = [
            (fill::ROW, self.label.as_str().into()),
            (fill::LOW, lowest.into()),
            (fill::HIGH, highest.into()),
        ];
        Question::Number {
            title: named(messages::MSG_NUMBER_PROMPT, &words),
            value: self.number(app),
            lowest: Some(lowest),
            highest: Some(highest),
        }
    }

    fn write_name(&self, app: &mut App, edit: &Edit) {
        if let Edit::Choice(name) = edit {
            let value = (name != NO_NAME).then(|| Data::text(name));
            self.write(app, value);
        }
    }

    fn write_number(&self, app: &mut App, kind: &str, edit: &Edit) {
        let (lowest, highest) = setting_limits(kind, &self.setting);
        let number = match edit {
            Edit::Number(number) => *number,
            Edit::Adjust(offset) => (self.number(app) + offset).clamp(lowest, highest),
            _ => return,
        };
        let value = (number != 0).then(|| Data::whole(number));
        self.write(app, value);
    }

    fn name_field(self, app: &App) -> Field {
        let name = self.name(app);
        let shown = if name == NO_NAME {
            marks::MSG_NONE_SHOWN
        } else {
            &name
        };
        let (asking, stepping) = (self.clone(), self.clone());
        Field::stepped_picker(&self.label, shown)
            .with_question(move |app| asking.name_question(app))
            .with_steps(move |app| Steps::from(stepping.names(app), &stepping.name(app)))
            .on_change(move |app, edit| self.write_name(app, edit))
    }

    fn number_field(self, app: &App, kind: &'static str) -> Field {
        let shown = self.number(app).to_string();
        let asking = self.clone();
        Field::stepped_prompt(&self.label, &shown)
            .with_question(move |app| asking.number_question(app, kind))
            .on_change(move |app, edit| self.write_number(app, kind, edit))
    }

    fn field(self, app: &App, kind: &'static str) -> Field {
        let cleared = self.clone();
        let field = if self.is_chosen_by_name() {
            self.name_field(app)
        } else {
            self.number_field(app, kind)
        };
        field
            .with_clear(legends::What::CLEAR)
            .on_clear(move |app| cleared.write(app, None))
    }
}

fn row(
    builder: &GeneratorFieldBuilder<'_>,
    generator_ref: &GeneratorRef,
    value: &'static str,
) -> Field {
    let label = named_in(labels::MSG_DRIFT_VALUE_LABELS, value);
    let mut cells = Vec::new();
    for version in DRIFT_VERSIONS {
        let cell = DriftCell {
            generator_ref: generator_ref.clone(),
            value,
            setting: format!("{version}_{value}"),
            label: label.clone(),
        };
        cells.push(cell.field(builder.app, builder.kind));
    }
    Field::with_cells(&label, cells)
}

impl View for DriftValuesView {
    fn fields(&'static self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let Some(generator_ref) = builder.generator_ref.clone() else {
            return Vec::new();
        };
        let mut rows = Vec::new();
        for value in VALUES {
            rows.push(row(builder, &generator_ref, value));
        }
        rows
    }

    fn has_own_field(&self) -> bool {
        false
    }
}
