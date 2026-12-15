// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row of a drift's table of values: a drifting value with a cell for each of its two versions.

use llamatron_core::data::Data;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::SettingId;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::choices::drifted_value::DriftedValue;
use llamatron_model::objects::generators::drift::versions_of;
use llamatron_model::values::tables::note::ROOT_NAMES;
use llamatron_session::document::settings::sorted_names;
use llamatron_strings::messages;

use crate::fields::field::{ChoiceStepper, Clearing, Edit, Field};
use crate::fields::question::Question;
use crate::fields::settings_target::SettingsTarget;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::prelude::*;

const NO_NAME: &str = "";

/// One version of a drifting value, as its cell edits it.
#[derive(Clone)]
struct DriftCell {
    generator_ref: GeneratorRef,
    value: DriftedValue,
    version: SettingId,
}

impl DriftCell {
    fn label(&self) -> &'static str {
        self.value.shown_name()
    }

    fn is_chosen_by_name(&self) -> bool {
        matches!(self.value, DriftedValue::Scale | DriftedValue::Root)
    }

    /// Stores the version in the generator, or takes it out with None.
    fn write(&self, app: &mut App, value: Option<Data>) {
        self.generator_ref.write(app, self.version, value);
    }

    fn stored(&self, app: &App) -> Option<Data> {
        self.generator_ref.stored_value(&app.session.document, self.version)
    }

    fn name(&self, app: &App) -> String {
        self.stored(app).map_or(NO_NAME.to_string(), |name| name.as_written())
    }

    fn number(&self, app: &App) -> i64 {
        self.stored(app).as_ref().and_then(Data::as_i64).unwrap_or(0)
    }

    /// The lowest and highest number the version takes.
    fn limits(&self, app: &App) -> (i64, i64) {
        let facts = self.generator_ref.row_facts(&app.session.document, self.version);
        facts.and_then(|facts| facts.range).unwrap_or((i64::MIN, i64::MAX))
    }

    fn names(&self, app: &App) -> Vec<String> {
        let mut names = vec![NO_NAME.to_string()];
        if self.value == DriftedValue::Root {
            names.extend(ROOT_NAMES.iter().map(|name| name.to_string()));
            return names;
        }
        let mut scales = Vec::new();
        for (name, _) in app.session.document.setlist().items(SetSectionWords::SCALES) {
            scales.push(name.clone());
        }
        names.extend(sorted_names(&scales));
        names
    }

    fn name_question(&self, app: &App) -> Question {
        let names = self.names(app);
        let mut options = names.clone();
        options[0] = marks::MSG_NONE_SHOWN.to_string();
        Question::choice_starting_at(self.label(), options, names, &self.name(app))
    }

    fn number_question(&self, app: &App) -> Question {
        let (lowest, highest) = self.limits(app);
        let words = [
            (fill::ROW, self.label().into()),
            (fill::LOW, lowest.into()),
            (fill::HIGH, highest.into()),
        ];
        Question::Text {
            title: named(messages::MSG_NUMBER_PROMPT, &words),
            value: self.number(app).to_string(),
        }
    }

    fn write_name(&self, app: &mut App, edit: &Edit) {
        if let Edit::Choice(name) = edit {
            let value = (name != NO_NAME).then(|| Data::text(name));
            self.write(app, value);
        }
    }

    fn write_number(&self, app: &mut App, edit: &Edit) {
        let (lowest, highest) = self.limits(app);
        let number = match edit {
            Edit::Adjust(offset) => Some((self.number(app) + offset).clamp(lowest, highest)),
            _ => edit.read_number(app, WholeKind::between(lowest, highest)),
        };
        let Some(number) = number else {
            return;
        };
        let value = (number != 0).then_some(Data::whole(number));
        self.write(app, value);
    }

    fn name_field(self, app: &App) -> Field {
        let name = self.name(app);
        let shown = if name == NO_NAME { marks::MSG_NONE_SHOWN } else { &name };
        let (asking, stepping) = (self.clone(), self.clone());
        Field::stepped_picker(self.label(), shown)
            .with_question(move |app| asking.name_question(app))
            .with_steps(move |app| ChoiceStepper::from(stepping.names(app), &stepping.name(app)))
            .on_change(move |app, edit| self.write_name(app, edit))
    }

    fn number_field(self, app: &App) -> Field {
        let shown = self.number(app).to_string();
        let asking = self.clone();
        Field::stepped_prompt(self.label(), &shown)
            .with_question(move |app| asking.number_question(app))
            .on_change(move |app, edit| self.write_number(app, edit))
    }

    fn field(self, app: &App) -> Field {
        let cleared = self.clone();
        let field =
            if self.is_chosen_by_name() { self.name_field(app) } else { self.number_field(app) };
        field.with_clear(Clearing::Clear).on_clear(move |app| cleared.write(app, None))
    }
}

/// A drifting value's row, a cell for each of its versions, A's and B's.
pub(crate) fn drift_row(app: &App, generator_ref: &GeneratorRef, value: DriftedValue) -> Field {
    let mut cells = Vec::new();
    for version in versions_of(value) {
        let cell = DriftCell { generator_ref: generator_ref.clone(), value, version };
        cells.push(cell.field(app));
    }
    Field::with_cells(value.shown_name(), cells)
}
