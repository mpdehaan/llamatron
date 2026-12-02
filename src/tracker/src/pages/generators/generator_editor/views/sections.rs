// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A musician's table of the song's kinds of section: whether it plays in each, and how much of it. It shows no
//! field of its own.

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

/// The kinds of section the current song's scenes are.
fn used_kinds(app: &App) -> Vec<String> {
    let mut kinds = Vec::new();
    for scene in app.document.song().scenes() {
        let written = scene.stored_value(SceneSetting::SECTION);
        kinds.extend(written.and_then(Data::as_str).map(str::to_string));
    }
    kinds
}

/// What a musician has of its own for a kind of section, by where the musician lives.
#[derive(Clone)]
struct SectionSettings {
    generator_ref: GeneratorRef,
    kind: &'static str,
    /// What each setting is where the musician writes none.
    defaults: &'static [(&'static str, Plain)],
}

impl SectionSettings {
    /// Write one of the settings, left out of the file where it is the one the musician takes unwritten.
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
    /// One of the musician's settings for a kind of section, where it writes one.
    fn own(&self, made: &GeneratorFieldBuilder<'_>, kind: &str, setting: &str) -> Option<Data> {
        let by_section = made.stored_value(generator_names::BY_SECTION)?;
        let value = by_section.get(kind)?.get(setting)?;
        (!value.is_null()).then(|| value.clone())
    }

    /// The kinds of section the table has a row for: those the song's scenes are, and those the musician has a
    /// setting for.
    fn kinds(&self, made: &GeneratorFieldBuilder<'_>) -> Vec<&'static str> {
        let used = used_kinds(made.app);
        let mut kinds = Vec::new();
        for kind in SECTION_KINDS {
            let is_used = used.iter().any(|each| each == kind);
            let plays = self.own(made, kind, self.plays);
            let played = self.own(made, kind, self.played);
            if is_used || plays.is_some() || played.is_some() {
                kinds.push(*kind);
            }
        }
        kinds
    }

    /// The table's two columns' widths: each fits its heading and every value it can show.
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

    /// The cells of a kind of section's row: whether the musician plays in it, and how much of it, or that it sits
    /// out.
    fn cells(&'static self, made: &GeneratorFieldBuilder<'_>, kind: &'static str) -> Vec<Field> {
        let plays = self.own(made, kind, self.plays);
        let on = plays.is_none_or(|value| value.is_true());
        let Some(generator_ref) = made.generator_ref.clone() else {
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
        let played = self.own(made, kind, self.played);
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

    /// The table's caption over its columns' headings.
    fn captioned(&self, headings: &[String]) -> Caption {
        Caption {
            text: self.caption.to_string(),
            headings: headings.to_vec(),
        }
    }
}

impl View for SectionsView {
    /// A row a kind of section, the first under the table's caption and its columns' headings.
    fn fields(&'static self, made: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let widths = self.widths();
        let headings = vec![self.plays_label.to_string(), self.played_label.to_string()];
        let mut rows = Vec::new();
        for (place, kind) in self.kinds(made).into_iter().enumerate() {
            let caption = (place == 0).then(|| self.captioned(&headings));
            let row = TableRowControl {
                cells: self.cells(made, kind),
                widths: widths.clone(),
                caption,
                remark: None,
            };
            rows.push(Field::row_of_cells(kind, row));
        }
        rows
    }

    fn answers_its_field(&self) -> bool {
        false
    }
}
