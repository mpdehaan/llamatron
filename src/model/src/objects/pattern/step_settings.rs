// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of one note of a pattern, a setting for each of the pattern's rows, so that the note is read, described
//! and changed as every object with settings is.

use std::sync::OnceLock;

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::{KindValues, LabeledChoice};
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasSettings, ObjectSetting};
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::plain::{AsPlain as _, PlainValue};
use llamatron_core::editing::setting::{Setting, SettingId, Wording};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_strings::marks;

use crate::file::constants::file_format::PatternRowWords;
use crate::objects::pattern::rows::{
    plain_data, Plain, RowDescription, RowStorage, ROW_DESCRIPTIONS,
};

/// The value of one row of a pattern on one note.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StepValueKind(&'static RowDescription);

impl StepValueKind {
    /// The lowest and highest number the row takes.
    fn limits(&self) -> (i64, i64) {
        (self.0.lowest.unwrap_or(0), self.0.highest.unwrap_or(0))
    }

    /// Some of the row's choices, each as a step stores it, by its name.
    fn listed(&self, choices: &[Plain]) -> KindValues {
        let field = &self.0.field;
        let offered = |choice: &Plain| {
            let stored = (field.choice_data)(choice);
            LabeledChoice::of(PlainValue::of(Some(&stored)), (field.choice_label)(choice))
        };
        KindValues::Listed(choices.iter().map(offered).collect())
    }
}

impl ValueKind for StepValueKind {
    type Value = Data;
    type Default = Plain;

    fn default_value(&self, default: Plain) -> Data {
        plain_data(&default)
    }

    fn kind_default(&self) -> Data {
        plain_data(&self.0.blank)
    }

    fn taken(&self, _wording: &Wording, data: &Data) -> Result<Data, NearestValueError> {
        Ok(data.clone())
    }

    fn written(&self, value: &Data) -> Data {
        value.clone()
    }

    fn to_plain(&self, value: &Data) -> PlainValue {
        PlainValue::of(Some(value))
    }

    fn value_of(&self, plain: &PlainValue) -> Option<Data> {
        plain.clone().into_data()
    }

    fn offered(&self) -> KindValues {
        let (lowest, highest) = self.limits();
        match self.0.kind {
            RowStorage::ChosenSet(choices) => self.listed(choices),
            RowStorage::Toggle => KindValues::YesOrNo,
            RowStorage::Plain if !self.0.choices.is_empty() => self.listed(self.0.choices),
            RowStorage::Plain => KindValues::Between(lowest, highest),
        }
    }

    fn control(&self) -> ControlKind {
        match self.0.kind {
            RowStorage::ChosenSet(_) => ControlKind::MultiPicker,
            RowStorage::Toggle => ControlKind::Toggle,
            RowStorage::Plain if !self.0.choices.is_empty() => ControlKind::Chosen,
            RowStorage::Plain => ControlKind::Stepped,
        }
    }

    fn typed(&self, text: &str) -> Result<Data, ValueError> {
        let (lowest, highest) = self.limits();
        Ok(Data::whole(i64::typed(text)?.clamp(lowest, highest)))
    }
}

/// The setting of a row: one that plays its default where the note leaves it out, else one that plays nothing.
fn row_setting(row: &'static RowDescription) -> Setting<StepValueKind> {
    let kind = StepValueKind(row);
    let setting = match (row.default, row.kind) {
        (Some(default), _) => Setting::new(row.name, row.label, kind).defaulting_to(default),
        (None, RowStorage::Toggle) => Setting::new(row.name, row.label, kind),
        (None, _) => Setting::optional(row.name, row.label, kind),
    };
    let setting = setting.formatted_as(row.field.format);
    row.field.control.map_or(setting, |control| setting.drawn(control))
}

/// The setting of each row of a pattern, in the rows' order.
fn row_settings() -> &'static [Setting<StepValueKind>] {
    static SETTINGS: OnceLock<Vec<Setting<StepValueKind>>> = OnceLock::new();
    SETTINGS.get_or_init(|| ROW_DESCRIPTIONS.iter().map(row_setting).collect())
}

/// The id of the setting of a row, by the row's name.
pub(crate) fn row_setting_id(row: &str) -> Option<SettingId> {
    row_settings().iter().find(|setting| setting.name() == row).map(Setting::id)
}

/// Where a note is: the velocity one with none of its own plays at, and the keyswitch slots that the page offers.
pub(crate) struct NoteContext {
    pub(crate) default_velocity: i64,
    pub(crate) slots: Vec<LabeledChoice>,
}

/// One note's values, each under its row's name, a value of a blank step left out.
#[derive(Clone)]
pub(crate) struct StepSettings {
    settings: Settings,
}

impl HasSettings for StepSettings {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl StepSettings {
    /// A note's settings from its value on each row.
    pub(crate) fn from_values(value_of: impl Fn(&str) -> Option<Data>) -> StepSettings {
        let written = |row: &RowDescription| {
            let value = value_of(row.name).filter(|value| *value != plain_data(&row.blank))?;
            Some((row.name, value))
        };
        let data = Data::map_of(ROW_DESCRIPTIONS.iter().filter_map(written).collect());
        let names = ROW_DESCRIPTIONS.iter().map(|row| row.name);
        StepSettings { settings: Settings::read(&data, names) }
    }

    /// No settings, which play every row's blank value.
    pub(crate) fn blank() -> StepSettings {
        StepSettings::from_values(|_| None)
    }

    /// The text of a setting of a chord on a note that plays none, whose chord it would change.
    fn without_chord(&self, _context: &NoteContext) -> Option<&'static str> {
        let chord = row_settings().iter().find(|setting| setting.name() == PatternRowWords::CHORD);
        let has_chord = chord.is_some_and(|chord| self.settings.written(chord).is_some());
        (!has_chord).then_some(marks::MSG_NONE_SHOWN)
    }

    /// The setting of a row by its id, as the page of a note shows it.
    pub(crate) fn row(setting: SettingId) -> Option<ObjectSetting<StepSettings, NoteContext>> {
        let place = row_settings().iter().position(|row| row.id() == setting)?;
        let description = &ROW_DESCRIPTIONS[place];
        let field = &description.field;
        let mut row = ObjectSetting::of(&row_settings()[place]).none_labeled(field.none_label);
        if let Some(pages) = field.pages {
            row = row.grouped(pages);
        }
        if description.needs_chord {
            row = row.locked(StepSettings::without_chord);
        }
        if description.inherited {
            let velocity = |_: &StepSettings, context: &NoteContext| {
                PlainValue::Whole(context.default_velocity)
            };
            row = row.inherited_from(InheritedFrom::Song, velocity);
        } else if description.default.is_none() && description.lowest.is_some() {
            row = row.unset_label(|_, _| Some(marks::MSG_NONE_SHOWN.to_string()));
        }
        if description.name == PatternRowWords::KEYSWITCH {
            row = row.offering(|_, context| context.slots.clone());
        }
        Some(row)
    }
}
