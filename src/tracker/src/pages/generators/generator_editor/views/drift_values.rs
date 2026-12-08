// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The table of a drift's values, with a column for each of its two versions.

use llamatron_model::objects::generators::drift::{version_limits, DriftSettings};
use llamatron_model::values::tables::note::ROOT_NAMES;
use llamatron_names::file_format::{Section, DRIFT_VERSIONS};
use llamatron_names::{file_format, fill};
use llamatron_strings::{labels, legends, marks, messages, named};

use crate::document::settings::{named_in, sorted_names};
use crate::fields::field::{Edit, Field, Steps};
use crate::fields::question::Question;
use crate::page_core::app::App;
use crate::pages::generators::generator_editor::views::View;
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
    letter: &'static str,
    label: String,
}

impl DriftCell {
    fn is_chosen_by_name(&self) -> bool {
        self.value == file_format::SongSetting::SCALE
            || self.value == file_format::ScaleSetting::ROOT
    }

    /// Stores a scale's or a root's name in the generator, or takes it out with None.
    fn write_text(&self, app: &mut App, name: Option<String>) {
        let (letter, value) = (self.letter, self.value);
        self.generator_ref.change(app, |settings| {
            settings.set_version_text(letter, value, name)
        });
    }

    /// Stores a number in the generator, or takes it out with None.
    fn write_number_value(&self, app: &mut App, number: Option<i64>) {
        let (letter, value) = (self.letter, self.value);
        self.generator_ref.change(app, |settings| {
            settings.set_version_number(letter, value, number)
        });
    }

    /// Takes the value out of the generator.
    fn clear(&self, app: &mut App) {
        match self.is_chosen_by_name() {
            true => self.write_text(app, None),
            false => self.write_number_value(app, None),
        }
    }

    fn name(&self, app: &App) -> String {
        let settings = self.generator_ref.settings(&app.document);
        let name = settings.and_then(|settings| settings.own_version_text(self.letter, self.value));
        name.unwrap_or(NO_NAME.to_string())
    }

    fn number(&self, app: &App) -> i64 {
        let settings = self.generator_ref.settings(&app.document);
        let number =
            settings.and_then(|settings| settings.own_version_number(self.letter, self.value));
        number.unwrap_or(0)
    }

    /// The lowest and highest number the value takes.
    fn limits(&self) -> (i64, i64) {
        version_limits(self.letter, self.value).unwrap_or((i64::MIN, i64::MAX))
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

    fn number_question(&self, app: &App) -> Question {
        let (lowest, highest) = self.limits();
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
            let value = (name != NO_NAME).then(|| name.clone());
            self.write_text(app, value);
        }
    }

    fn write_number(&self, app: &mut App, edit: &Edit) {
        let (lowest, highest) = self.limits();
        let number = match edit {
            Edit::Number(number) => *number,
            Edit::Adjust(offset) => (self.number(app) + offset).clamp(lowest, highest),
            _ => return,
        };
        let value = (number != 0).then_some(number);
        self.write_number_value(app, value);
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

    fn number_field(self, app: &App) -> Field {
        let shown = self.number(app).to_string();
        let asking = self.clone();
        Field::stepped_prompt(&self.label, &shown)
            .with_question(move |app| asking.number_question(app))
            .on_change(move |app, edit| self.write_number(app, edit))
    }

    fn field(self, app: &App) -> Field {
        let cleared = self.clone();
        let field = if self.is_chosen_by_name() {
            self.name_field(app)
        } else {
            self.number_field(app)
        };
        field
            .with_clear(legends::What::CLEAR)
            .on_clear(move |app| cleared.clear(app))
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
            letter: version,
            label: label.clone(),
        };
        cells.push(cell.field(builder.app));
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
