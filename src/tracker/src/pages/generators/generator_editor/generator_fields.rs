// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Builds the fields of a generator's settings.

use llamatron_core::data::Data;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_model::objects::generators::musician::MusicianSettings;
use llamatron_model::objects::generators::{generator_setting_table, GeneratorSettings};
use llamatron_model::schema::tables::settings::{Described, Setting};

use super::views::choice::ChoiceOrder;
use super::views::view_behavior;
use super::writing::{data_text, plain_text};
use crate::fields::field::Field;
use crate::fields::tab_box::{FieldTab, TabColumn};
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::generators::view_edit::{with_view_handlers, ViewEdit};
use crate::prelude::*;
use crate::tables::generator_views::{
    view_of, ChoiceView, ColumnView, GeneratorView, SettingView, VIEWS,
};

pub struct GeneratorFieldBuilder<'a> {
    settings: GeneratorSettings,
    table: &'static [Setting],
    pub(super) generator_ref: Option<GeneratorRef>,
    pub(super) kind: &'static str,
    pub(super) view: &'static GeneratorView,
    pub(super) app: &'a App,
}

/// Whether a column shows in the chosen mode; a column that lists no modes shows in every mode.
pub(super) fn shows_in(column: &ColumnView, chosen: Option<&str>) -> bool {
    column.modes.is_empty()
        || column.modes.iter().any(|each| Some(plain_text(each).as_str()) == chosen)
}

impl<'a> GeneratorFieldBuilder<'a> {
    /// The value the generator writes for a field, as the page shows it; None where it writes none.
    pub(super) fn own_value(&self, field: GeneratorField) -> Option<Data> {
        field.value().own(&self.settings).into_data()
    }

    /// The generator's settings the page shows.
    pub(super) fn settings(&self) -> &GeneratorSettings {
        &self.settings
    }

    pub fn of(
        app: &'a App,
        kind: &'static str,
        generator_ref: &GeneratorRef,
    ) -> Option<GeneratorFieldBuilder<'a>> {
        let view = view_of(kind)?;
        let table = generator_setting_table(kind).unwrap_or(&[]);
        let held = generator_ref.settings(&app.document);
        let settings = held.or_else(|| GeneratorSettings::of_kind(kind))?;
        Some(GeneratorFieldBuilder {
            settings,
            table,
            generator_ref: Some(generator_ref.clone()),
            kind,
            view,
            app,
        })
    }

    /// Builds a scene's or a clip's shapes. They are in no generator, so the first view stands in.
    pub fn for_shapes(app: &'a App) -> Option<GeneratorFieldBuilder<'a>> {
        let settings = GeneratorSettings::of_kind(VIEWS[0].0)?;
        Some(GeneratorFieldBuilder {
            settings,
            table: &[],
            generator_ref: None,
            kind: VIEWS[0].0,
            view: VIEWS[0].1,
            app,
        })
    }

    pub fn mode(&self) -> Option<String> {
        self.view.mode.map(|mode| self.chosen(mode))
    }

    /// By default, a built-in generator is off and a generator of the set is on.
    fn is_enabled(&self) -> bool {
        let generator_ref = self.generator_ref.as_ref();
        generator_ref.is_none_or(|generator_ref| generator_ref.is_enabled(&self.app.document))
    }

    /// The field that switches the generator on and off; none for a scene's or a clip's shapes, in no generator.
    pub(super) fn enabled_field(&self) -> Option<Field> {
        Some(self.generator_ref.as_ref()?.enabled_field(self.app))
    }

    pub(super) fn column_fields(&mut self, column: &'static ColumnView) -> Vec<Field> {
        let mut fields = Vec::new();
        for setting in column.settings {
            fields.extend(self.fields_of(setting));
        }
        fields
    }

    /// The labels of the generator's Enabled field, its Mode and the fields of every column, whichever mode shows it.
    pub(super) fn every_label(&mut self) -> Vec<String> {
        let mut fields: Vec<Field> = self.enabled_field().into_iter().collect();
        fields.extend(self.mode_fields());
        for column in self.view.columns {
            fields.extend(self.column_fields(column));
        }
        fields.iter().map(Field::display_label).collect()
    }

    fn unheaded_fields(&mut self, setting: &'static SettingView) -> Vec<Field> {
        let mut fields = self.fields_of(setting);
        fields.retain(|field| !field.is_heading());
        fields
    }

    fn tab_columns(&mut self, column: &'static ColumnView) -> Vec<TabColumn> {
        let mut own = Vec::new();
        let mut sections = Vec::new();
        for setting in column.settings {
            let SettingView::Section(section) = setting else {
                own.extend(self.unheaded_fields(setting));
                continue;
            };
            let mut fields = Vec::new();
            for inside in section.settings {
                fields.extend(self.unheaded_fields(inside));
            }
            sections.push(TabColumn::new(Some(section.heading), fields));
        }
        let mut columns = Vec::new();
        if !own.is_empty() {
            columns.push(TabColumn::new(column.heading, own));
        }
        columns.extend(sections);
        columns
    }

    pub fn tab(&mut self, label: &str) -> FieldTab {
        let mut top: Vec<Field> = self.enabled_field().into_iter().collect();
        top.extend(self.mode_fields());
        let chosen = self.mode();
        let mut columns = Vec::new();
        for column in self.view.columns {
            if shows_in(column, chosen.as_deref()) {
                columns.extend(self.tab_columns(column));
            }
        }
        let mut tab = FieldTab::new(label, columns);
        tab.top = top;
        tab.on = Some(self.is_enabled());
        tab
    }

    pub(super) fn chosen(&self, setting: &SettingView) -> String {
        let SettingView::Choice(ChoiceView { setting, default, .. }) = setting else {
            return String::new();
        };
        self.own_value(*setting).map_or_else(|| plain_text(default), |value| data_text(&value))
    }

    pub(super) fn limits_of(&self, field: GeneratorField) -> (Option<i64>, Option<i64>) {
        match field.described_in(self.table).copied() {
            Some(Described::WholeNumber { lowest, highest, .. }) => (lowest, highest),
            _ => (None, None),
        }
    }

    pub(super) fn holds(&self, condition: &str) -> bool {
        if condition == generators::PLAYS_PITCHES {
            return self.musician_kind().plays_pitches;
        }
        self.settings.tune_from().is_some()
    }

    pub(super) fn fields_of(&mut self, setting: &'static SettingView) -> Vec<Field> {
        let fields = view_behavior(setting).fields(self);
        self.handled(setting, fields)
    }

    /// The field of the setting that chooses the generator's mode, its choices sorted by name, where the generator has
    /// a mode.
    pub(super) fn mode_fields(&mut self) -> Vec<Field> {
        let Some(setting) = self.view.mode else {
            return Vec::new();
        };
        let SettingView::Choice(choice) = setting else {
            return self.fields_of(setting);
        };
        let field = choice.choice_field(self, ChoiceOrder::ByName);
        self.handled(setting, vec![field])
    }

    /// A setting's fields, the first answering keys through the generator it belongs to.
    fn handled(&self, setting: &'static SettingView, fields: Vec<Field>) -> Vec<Field> {
        let view = view_behavior(setting);
        let Some(generator_ref) = self.generator_ref.clone() else {
            return fields;
        };
        if !view.has_own_field() {
            return fields;
        }
        let mut handled = fields;
        if handled.is_empty() {
            return handled;
        }
        let view_edit = ViewEdit { generator_ref, kind: self.kind, view: setting };
        let first = handled.remove(0);
        handled.insert(0, with_view_handlers(first, view_edit));
        handled
    }
}
