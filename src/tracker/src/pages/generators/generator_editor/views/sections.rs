// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The table of what a musician plays in each kind of song section.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::settings::Plain;
use llamatron_model::schema::validation::plain_data;
use llamatron_names::file_format::{SceneSetting, SECTION_KINDS};
use llamatron_names::generator_names;
use llamatron_names::pairs::lookup;
use llamatron_strings::marks;

use crate::document::settings::with_inner_setting;
use crate::fields::controls::table_row::{Caption, TableRowControl};
use crate::fields::field::{ChoiceField, Edit, Field};
use crate::fields::settings_target::SettingsTarget;
use crate::page_core::app::App;
use crate::pages::generators::generator_editor::views::View;
use crate::pages::generators::generator_editor::writing::{data_text, plain_text};
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::tables::generator_views::SectionsView;
use crate::widgets::panels::table::{widths, TableColumn};

fn used_kinds(app: &App) -> Vec<String> {
    let mut kinds = Vec::new();
    for scene in app.document.song().scenes() {
        let written = scene.stored_value(SceneSetting::SECTION);
        kinds.extend(written.and_then(Data::as_str).map(str::to_string));
    }
    kinds
}

#[derive(Clone)]
struct SectionSettings {
    generator_ref: GeneratorRef,
    kind: &'static str,
    defaults: &'static [(&'static str, Plain)],
}

impl SectionSettings {
    fn write(&self, app: &mut App, setting: &str, value: Data) {
        let default = lookup(self.defaults, &setting).map(plain_data);
        let written = (default.as_ref() != Some(&value)).then_some(value);
        let by_section = self
            .generator_ref
            .stored_value(&app.document, generator_names::BY_SECTION);
        let changed = with_inner_setting(by_section, self.kind, setting, written);
        self.generator_ref
            .write(app, generator_names::BY_SECTION, changed);
    }
}

impl SectionsView {
    fn own(&self, builder: &GeneratorFieldBuilder<'_>, kind: &str, setting: &str) -> Option<Data> {
        let by_section = builder.stored_value(generator_names::BY_SECTION)?;
        let value = by_section.get(kind)?.get(setting)?;
        (!value.is_null()).then(|| value.clone())
    }

    fn kinds(&self, builder: &GeneratorFieldBuilder<'_>) -> Vec<&'static str> {
        let used = used_kinds(builder.app);
        let mut kinds = Vec::new();
        for kind in SECTION_KINDS {
            let is_used = used.iter().any(|each| each == kind);
            let plays = self.own(builder, kind, self.plays);
            let played = self.own(builder, kind, self.played);
            if is_used || plays.is_some() || played.is_some() {
                kinds.push(*kind);
            }
        }
        kinds
    }

    fn widths(&self) -> Vec<usize> {
        let toggle_marks = [marks::MSG_TOGGLE_ON, marks::MSG_FIELD_TOGGLE_OFF];
        let toggle_values = toggle_marks.map(str::to_string);
        let mut played_values = Vec::new();
        for choice in self.played_choices {
            played_values.push(plain_text(choice));
        }
        let (toggle_picks, played_picks) = (false, true);
        widths(&[
            TableColumn::fitting(self.plays_label, &toggle_values, toggle_picks),
            TableColumn::fitting(self.played_label, &played_values, played_picks),
        ])
    }

    fn cells(&'static self, builder: &GeneratorFieldBuilder<'_>, kind: &'static str) -> Vec<Field> {
        let plays = self.own(builder, kind, self.plays);
        let on = plays.is_none_or(|value| value.is_true());
        let Some(generator_ref) = builder.generator_ref.clone() else {
            return Vec::new();
        };
        let section = SectionSettings {
            generator_ref,
            kind,
            defaults: self.defaults,
        };
        let switched = section.clone();
        let toggle = Field::toggle(self.plays_label, on)
            .on_press(move |app| switched.write(app, self.plays, Data::Bool(!on)));
        if !on {
            let sits_out = Field::fixed(self.played_label, marks::MSG_SITS_OUT_SHOWN);
            return vec![toggle, sits_out];
        }
        let played = self.own(builder, kind, self.played);
        let current = played.map_or(generator_names::WHOLE.to_string(), |value| {
            data_text(&value)
        });
        let mut choices = Vec::new();
        for choice in self.played_choices {
            choices.push(plain_text(choice));
        }
        let how_much = Field::choice(ChoiceField {
            label: self.played_label,
            choices,
            current: &current,
            ..ChoiceField::default()
        });
        let how_much = how_much.on_change(move |app, edit| {
            if let Edit::Choice(chosen) = edit {
                section.write(app, self.played, Data::text(chosen));
            }
        });
        vec![toggle, how_much]
    }

    fn caption(&self, headings: &[String]) -> Caption {
        Caption {
            text: self.caption.to_string(),
            headings: headings.to_vec(),
        }
    }
}

impl View for SectionsView {
    fn fields(&'static self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let widths = self.widths();
        let headings = vec![self.plays_label.to_string(), self.played_label.to_string()];
        let mut rows = Vec::new();
        for (place, kind) in self.kinds(builder).into_iter().enumerate() {
            let caption = (place == 0).then(|| self.caption(&headings));
            let row = TableRowControl {
                cells: self.cells(builder, kind),
                widths: widths.clone(),
                caption,
                remark: None,
            };
            rows.push(Field::row_of_cells(kind, row));
        }
        rows
    }

    fn has_own_field(&self) -> bool {
        false
    }
}
