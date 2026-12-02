// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A generator's settings as fields: its views read from the generator's data, section by section and tab by tab,
//! each view made the field of its kind.

use llamatron_model::file::data::Data;
use llamatron_model::objects::named::generator_setting_table;
use llamatron_model::schema::tables::file_format::GENERATOR_ENABLED;
use llamatron_model::schema::tables::settings::{Described, Setting};
use llamatron_names::generator_names;

use super::views::acting;
use super::writing::{data_text, plain_text};
use crate::fields::field::Field;
use crate::fields::tab_box::{Tab, TabColumn};
use crate::page_core::app::App;
use crate::pages::generators::generator_home::GeneratorHome;
use crate::pages::generators::view_edit::{with_view_handlers, ViewEdit};
use crate::tables::generator_views::{
    view_of, ChoiceView, ColumnView, GeneratorView, SettingView, VIEWS,
};

/// What a page asks of a generator's settings while its fields are made: its data as written, its table of settings,
/// and whether it is built into a track or a clip, which is off until enabled.
pub struct GeneratorFieldBuilder<'a> {
    data: &'a Data,
    table: &'static [Setting],
    /// Where the generator lives, which answers its fields' events; none for the shapes a scene or a clip holds.
    pub(super) home: Option<GeneratorHome>,
    /// The generator's kind, as its view is named.
    pub(super) kind: &'static str,
    pub(super) view: &'static GeneratorView,
    pub(super) app: &'a App,
}

/// Whether a column of a view shows in a mode of the generator: one that names no modes shows in every mode.
pub(super) fn shows_in(column: &ColumnView, mode: Option<&str>) -> bool {
    if column.modes.is_empty() {
        return true;
    }
    let mut modes = column.modes.iter();
    modes.any(|each| Some(plain_text(each).as_str()) == mode)
}

impl<'a> GeneratorFieldBuilder<'a> {
    pub(super) fn stored_value(&self, setting: &str) -> Option<&'a Data> {
        self.data.get(setting).filter(|value| !value.is_null())
    }

    /// The fields made from a generator's data, its kind naming its view and its table of settings.
    pub fn of(
        app: &'a App,
        kind: &'static str,
        data: &'a Data,
        home: &GeneratorHome,
    ) -> Option<GeneratorFieldBuilder<'a>> {
        let view = view_of(kind)?;
        let table = generator_setting_table(kind).unwrap_or(&[]);
        Some(GeneratorFieldBuilder {
            data,
            table,
            home: Some(home.clone()),
            kind,
            view,
            app,
        })
    }

    /// The fields made from a scene's or a clip's data, which no generator's view describes, for the shapes they hold.
    pub fn over(app: &'a App, data: &'a Data) -> GeneratorFieldBuilder<'a> {
        GeneratorFieldBuilder {
            data,
            table: &[],
            home: None,
            kind: VIEWS[0].0,
            view: VIEWS[0].1,
            app,
        }
    }

    /// A shape's section.
    pub fn shape_section(&mut self, shape: &str) -> Vec<Field> {
        self.shape_fields(shape)
    }

    /// The generator's mode, as its view's mode setting chooses it, where its view has one.
    pub fn mode(&self) -> Option<String> {
        self.view.mode.map(|mode| self.chosen(mode))
    }

    pub fn is_enabled(&self) -> bool {
        match self.stored_value(GENERATOR_ENABLED) {
            Some(value) => value.is_true(),
            None => !self.home.as_ref().is_some_and(GeneratorHome::is_built_in),
        }
    }

    /// The fields of every setting of a column of the view, one under another.
    pub(super) fn column_fields(&mut self, column: &'static ColumnView) -> Vec<Field> {
        let mut fields = Vec::new();
        for setting in column.settings {
            fields.extend(self.fields_of(setting));
        }
        fields
    }

    /// The fields a view shows in a column of a tab, which heads its columns itself and so shows no heading among
    /// them.
    fn unheaded_fields(&mut self, setting: &'static SettingView) -> Vec<Field> {
        let mut fields = self.fields_of(setting);
        fields.retain(|field| !field.is_heading());
        fields
    }

    /// A column of the view as a tab's columns: its own settings under its heading, then each of its sections a
    /// column of its own.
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

    /// The generator as a tab of a track's or a clip's page: whether it is on and its mode across the top, then its
    /// columns, each section of its view a column of its own.
    pub fn tab(&mut self, label: &str) -> Tab {
        let mut top = vec![self.enabled_field()];
        let view = self.view;
        let mode = self.mode();
        if let Some(mode_view) = view.mode {
            top.extend(self.fields_of(mode_view));
        }
        let mut columns = Vec::new();
        for column in view.columns {
            if shows_in(column, mode.as_deref()) {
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

    /// Whether a condition a field shows only when holds: the musician plays pitches, or names a tune.
    pub(super) fn holds(&self, condition: &str) -> bool {
        if condition == generator_names::PLAYS_PITCHES {
            return self.musician_kind().plays_pitches;
        }
        self.stored_value(generator_names::TUNE_FROM).is_some()
    }

    /// The fields a view shows, the one the view itself shows answering its events through the generator's home,
    /// where it is known.
    pub(super) fn fields_of(&mut self, setting: &'static SettingView) -> Vec<Field> {
        let view = acting(setting);
        let fields = view.fields(self);
        let Some(home) = self.home.clone() else {
            return fields;
        };
        if !view.answers_its_field() {
            return fields;
        }
        let mut fields = fields.into_iter();
        let Some(first) = fields.next() else {
            return Vec::new();
        };
        let view_edit = ViewEdit {
            home,
            kind: self.kind,
            view: setting,
        };
        let mut handled = vec![with_view_handlers(first, view_edit)];
        handled.extend(fields);
        handled
    }
}
