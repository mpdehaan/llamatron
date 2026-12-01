// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A generator's settings as fields: its views read from the generator's data, section by section and tab by tab,
//! each view made the field of its kind.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::file_format::GENERATOR_ENABLED;
use llamatron_model::schema::tables::settings::Described;
use llamatron_names::words;
use llamatron_strings::{legends, marks};

use super::tables::SectionTable;
use super::writing::{data_text, plain_text};
use crate::fields::field::Field;
use crate::pages::generators::generator_home::GeneratorHome;
use crate::pages::generators::view_edit::{with_view_handlers, ViewEdit};
use crate::tables::generator_views::{
    view_of, ChoiceView, GaugeView, GeneratorView, InheritedChoiceView, NumberView, SettingView,
    ToggleView, VIEWS,
};
use crate::ui::app::App;

/// What a page asks of a generator's settings while its fields are made: its data as written, its table of settings,
/// and whether it is built into a track or a clip, which is off until enabled.
pub struct Made<'a> {
    data: &'a Data,
    table: &'static [llamatron_model::schema::tables::settings::Setting],
    /// Where the generator lives, which answers its fields' events; none for the shapes a scene or a clip holds.
    pub(super) home: Option<GeneratorHome>,
    /// The generator's kind, as its view is named.
    pub(super) kind: &'static str,
    pub(super) view: &'static GeneratorView,
    pub(super) app: &'a App,
}

/// The setting a view shows, where it shows one.
pub(super) fn setting_name(view: &SettingView) -> Option<&'static str> {
    match view {
        SettingView::Choice(ChoiceView { setting, .. })
        | SettingView::Number(NumberView { setting, .. })
        | SettingView::Toggle(ToggleView { setting, .. })
        | SettingView::Octave { setting, .. }
        | SettingView::Track { setting, .. }
        | SettingView::Offsets { setting, .. }
        | SettingView::InheritedChoice(InheritedChoiceView { setting, .. })
        | SettingView::Gauge(GaugeView { setting, .. })
        | SettingView::Time { setting, .. }
        | SettingView::Steps { setting, .. } => Some(setting),
        _ => None,
    }
}

/// Whether a view shows a field of its own, the first it makes, which answers the view's events: a view that only
/// lays out other views, or a table of cells, shows none.
fn shows_a_field_of_its_own(view: &SettingView) -> bool {
    let lays_out_others = matches!(
        view,
        SettingView::When { .. } | SettingView::DriftValues | SettingView::Sections { .. }
    );
    !lays_out_others
}

impl<'a> Made<'a> {
    pub(super) fn written(&self, setting: &str) -> Option<&'a Data> {
        self.data.get(setting).filter(|value| !value.is_null())
    }

    /// The fields made from a generator's data, its kind naming its view and its table of settings.
    pub fn of(
        app: &'a App,
        kind: &'static str,
        data: &'a Data,
        home: &GeneratorHome,
    ) -> Option<Made<'a>> {
        let view = view_of(kind)?;
        let table = llamatron_model::objects::named::plugin_table(kind).unwrap_or(&[]);
        Some(Made {
            data,
            table,
            home: Some(home.clone()),
            kind,
            view,
            app,
        })
    }

    /// The fields made from a scene's or a clip's data, which no generator's view describes, for the shapes they hold.
    pub fn over(app: &'a App, data: &'a Data) -> Made<'a> {
        Made {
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
        match self.written(GENERATOR_ENABLED) {
            Some(value) => value.is_true(),
            None => !self.home.as_ref().is_some_and(GeneratorHome::is_built_in),
        }
    }

    /// The generator as a tab of a track's or a clip's page: whether it is on and its mode across the top, then its columns,
    /// each section of its view a column of its own.
    pub fn tab(&mut self, label: &str) -> crate::widgets::panels::tab_box::Tab {
        use crate::widgets::panels::tab_box::{Tab, TabColumn};
        let mut top = vec![self.enabled_field()];
        let view = self.view;
        let mode = view.mode.map(|mode| self.chosen(mode));
        if let Some(mode_view) = view.mode {
            top.extend(self.fields_of(mode_view));
        }
        let mut columns = Vec::new();
        for column in view.columns {
            if !column.modes.is_empty()
                && !column
                    .modes
                    .iter()
                    .any(|each| Some(plain_text(each)) == mode)
            {
                continue;
            }
            let mut own = Vec::new();
            let mut sections = Vec::new();
            for setting in column.settings {
                if let SettingView::Section { heading, settings } = setting {
                    let mut fields: Vec<Field> = settings
                        .iter()
                        .flat_map(|inside| self.fields_of(inside))
                        .collect();
                    fields.retain(|field| !field.is_heading());
                    sections.push(TabColumn::new(Some(heading), fields));
                } else {
                    let mut fields = self.fields_of(setting);
                    fields.retain(|field| !field.is_heading());
                    own.extend(fields);
                }
            }
            if !own.is_empty() {
                columns.push(TabColumn::new(column.heading, own));
            }
            columns.extend(sections);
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
        self.written(setting)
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
    fn holds(&self, condition: &str) -> bool {
        if condition == words::PLAYS_PITCHES {
            return self.musician_kind().1;
        }
        self.written(words::TUNE_FROM).is_some()
    }

    /// The fields a view shows, the one the view itself shows answering its events through the generator's home,
    /// where it is known.
    pub(super) fn fields_of(&mut self, setting: &'static SettingView) -> Vec<Field> {
        let fields = self.view_fields(setting);
        let Some(home) = self.home.clone() else {
            return fields;
        };
        if !shows_a_field_of_its_own(setting) {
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

    /// The fields a view shows, the first of them the view's own.
    fn view_fields(&mut self, setting: &'static SettingView) -> Vec<Field> {
        match setting {
            SettingView::Choice(view) => self.choice_field(view),
            SettingView::Number(view) => self.number_field(view),
            SettingView::Toggle(view) => self.toggle_field(view),
            SettingView::Octave { .. } => self.octave_field(setting),
            SettingView::Track { setting, label } => self.track_field(setting, label),
            SettingView::Offsets { setting, label } => self.offsets_field(setting, label),
            SettingView::Time {
                setting,
                label,
                first,
            } => vec![self.time_field(
                label,
                setting,
                first.unwrap_or(marks::MSG_PATTERN_STEP_SHOWN),
            )],
            SettingView::Steps { label, .. } => {
                vec![Field::custom(label, marks::MSG_CONFIGURE_STEPS)
                    .with_enter(legends::What::EDIT)]
            }
            SettingView::Restart => self.restart_field(),
            SettingView::Gauge(view) => self.gauge_field(view),
            SettingView::When { view, when } => {
                if !self.holds(when) {
                    return Vec::new();
                }
                self.fields_of(view)
            }
            SettingView::Progression { label } => self.progression_field(label),
            SettingView::Shape { shape } => self.shape_fields(shape),
            SettingView::DriftValues => self.drift_rows(),
            SettingView::Sections {
                caption,
                plays,
                plays_label,
                played,
                played_label,
                played_choices,
                defaults: _,
            } => self.section_table(SectionTable {
                caption,
                plays: (plays, plays_label),
                played: (played, played_label),
                choices: played_choices,
            }),
            SettingView::InheritedChoice(view) => self.inherited_choice_field(view),
            SettingView::GuitarBar { label } => {
                vec![Field::custom(label, &self.bar_shown()).with_enter(legends::What::EDIT)]
            }
            SettingView::Section { heading, settings } => self.section_fields(heading, settings),
        }
    }

    /// A section's heading, marked where a setting inside it is written, and its settings' fields.
    fn section_fields(&mut self, heading: &str, settings: &'static [SettingView]) -> Vec<Field> {
        let is_set = settings
            .iter()
            .any(|inside| setting_name(inside).is_some_and(|name| self.written(name).is_some()));
        let mut fields = vec![Field::heading(heading, is_set)];
        for inside in settings.iter() {
            fields.extend(self.fields_of(inside));
        }
        fields
    }
}
