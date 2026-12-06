// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Builds the fields of a generator's settings.

use llamatron_model::file::data::Data;
use llamatron_model::objects::named::generator_setting_table;
use llamatron_model::schema::tables::settings::{Described, Plain, Setting};
use llamatron_names::file_format::GENERATOR_ENABLED;
use llamatron_names::generator_names;

use super::views::choice::ChoiceOrder;
use super::views::view_behavior;
use super::writing::{data_text, plain_text};
use crate::fields::field::Field;
use crate::fields::tab_box::{Tab, TabColumn};
use crate::page_core::app::App;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::generators::view_edit::{with_view_handlers, ViewEdit};
use crate::tables::generator_views::{
    view_of, ChoiceView, ColumnView, GeneratorView, SettingView, SubModeView, VIEWS,
};

pub struct GeneratorFieldBuilder<'a> {
    data: &'a Data,
    table: &'static [Setting],
    pub(super) generator_ref: Option<GeneratorRef>,
    pub(super) kind: &'static str,
    pub(super) view: &'static GeneratorView,
    pub(super) app: &'a App,
}

/// The mode a generator's page shows, and the sub-mode within it where the mode offers one.
pub(super) struct ChosenModes {
    pub mode: Option<String>,
    pub sub_mode: Option<String>,
}

/// Whether a list of modes holds a chosen one; an empty list holds every mode.
fn lists(modes: &[Plain], chosen: Option<&str>) -> bool {
    modes.is_empty()
        || modes
            .iter()
            .any(|each| Some(plain_text(each).as_str()) == chosen)
}

/// Whether a column shows in the chosen mode and sub-mode.
pub(super) fn shows_in(column: &ColumnView, chosen: &ChosenModes) -> bool {
    lists(column.modes, chosen.mode.as_deref())
        && lists(column.sub_modes, chosen.sub_mode.as_deref())
}

impl<'a> GeneratorFieldBuilder<'a> {
    pub(super) fn stored_value(&self, setting: &str) -> Option<&'a Data> {
        self.data.get(setting).filter(|value| !value.is_null())
    }

    pub fn of(
        app: &'a App,
        kind: &'static str,
        data: &'a Data,
        generator_ref: &GeneratorRef,
    ) -> Option<GeneratorFieldBuilder<'a>> {
        let view = view_of(kind)?;
        let table = generator_setting_table(kind).unwrap_or(&[]);
        Some(GeneratorFieldBuilder {
            data,
            table,
            generator_ref: Some(generator_ref.clone()),
            kind,
            view,
            app,
        })
    }

    /// Builds a scene's or a clip's shapes. They are in no generator, so the first view stands in.
    pub fn for_shapes(app: &'a App, data: &'a Data) -> GeneratorFieldBuilder<'a> {
        GeneratorFieldBuilder {
            data,
            table: &[],
            generator_ref: None,
            kind: VIEWS[0].0,
            view: VIEWS[0].1,
            app,
        }
    }

    pub fn mode(&self) -> Option<String> {
        self.view.mode.map(|mode| self.chosen(mode))
    }

    /// The sub-mode the view offers in its chosen mode, or None where the mode offers none.
    fn offered_sub_mode(&self) -> Option<&'static SubModeView> {
        let sub_mode = self.view.sub_mode?;
        let mode = self.mode();
        lists(sub_mode.modes, mode.as_deref()).then_some(sub_mode)
    }

    /// The mode the page shows, and the sub-mode within it.
    pub(super) fn chosen_modes(&self) -> ChosenModes {
        ChosenModes {
            mode: self.mode(),
            sub_mode: self
                .offered_sub_mode()
                .map(|sub_mode| self.chosen(&sub_mode.view)),
        }
    }

    /// The fields at the top of the page that choose the mode, and the sub-mode where the mode offers one, each
    /// listing its choices by name.
    pub(super) fn modes_fields(&mut self) -> Vec<Field> {
        let mut fields = Vec::new();
        if let Some(mode_view) = self.view.mode {
            fields.extend(self.mode_fields(mode_view));
        }
        if let Some(sub_mode) = self.offered_sub_mode() {
            fields.extend(self.mode_fields(&sub_mode.view));
        }
        fields
    }

    /// By default, a built-in generator is off and a generator of the set is on.
    pub fn is_enabled(&self) -> bool {
        match self.stored_value(GENERATOR_ENABLED) {
            Some(value) => value.is_true(),
            None => !self
                .generator_ref
                .as_ref()
                .is_some_and(GeneratorRef::is_built_in),
        }
    }

    pub(super) fn column_fields(&mut self, column: &'static ColumnView) -> Vec<Field> {
        let mut fields = Vec::new();
        for setting in column.settings {
            fields.extend(self.fields_of(setting));
        }
        fields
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

    pub fn tab(&mut self, label: &str) -> Tab {
        let mut top = vec![self.enabled_field()];
        top.extend(self.modes_fields());
        let chosen = self.chosen_modes();
        let mut columns = Vec::new();
        for column in self.view.columns {
            if shows_in(column, &chosen) {
                columns.extend(self.tab_columns(column));
            }
        }
        let mut tab = Tab::new(label, columns);
        tab.top = top;
        tab.on = Some(self.is_enabled());
        tab
    }

    pub(super) fn chosen(&self, setting: &SettingView) -> String {
        let SettingView::Choice(ChoiceView {
            setting, default, ..
        }) = setting
        else {
            return String::new();
        };
        self.stored_value(setting)
            .map_or_else(|| plain_text(default), data_text)
    }

    pub(super) fn limits_of(&self, setting: &str) -> (Option<i64>, Option<i64>) {
        match self
            .table
            .iter()
            .find(|found| found.name == setting)
            .map(|found| found.described)
        {
            Some(Described::WholeNumber {
                lowest, highest, ..
            }) => (lowest, highest),
            _ => (None, None),
        }
    }

    pub(super) fn holds(&self, condition: &str) -> bool {
        if condition == generator_names::PLAYS_PITCHES {
            return self.musician_kind().plays_pitches;
        }
        self.stored_value(generator_names::TUNE_FROM).is_some()
    }

    pub(super) fn fields_of(&mut self, setting: &'static SettingView) -> Vec<Field> {
        let fields = view_behavior(setting).fields(self);
        self.handled(setting, fields)
    }

    /// The field of the setting that chooses the generator's mode, its choices sorted by name.
    fn mode_fields(&mut self, setting: &'static SettingView) -> Vec<Field> {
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
        let view_edit = ViewEdit {
            generator_ref,
            kind: self.kind,
            view: setting,
        };
        let first = handled.remove(0);
        handled.insert(0, with_view_handlers(first, view_edit));
        handled
    }
}
