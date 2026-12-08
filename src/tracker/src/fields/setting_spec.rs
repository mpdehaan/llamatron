// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Describes how a setting is shown and edited, beyond what its schema says.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_model::schema::tables::settings::Plain;
use llamatron_strings::spoken::as_words;

use crate::document::settings::named_in;
use crate::fields::field::{EndBehavior, Explanation, Field};
use crate::fields::settings_target::SettingsTarget;
use crate::page_core::app::App;
use crate::widgets::controls::from_above::Above;

#[derive(Clone, Copy)]
pub enum ChoiceLabels {
    AsStored,
    Words,
    Table(&'static [(&'static str, &'static str)]),
}

impl ChoiceLabels {
    pub fn label(self, choice: &str) -> String {
        match self {
            ChoiceLabels::AsStored => choice.to_string(),
            ChoiceLabels::Words => as_words(choice),
            ChoiceLabels::Table(table) => named_in(table, choice),
        }
    }
}

pub struct Inherited<T> {
    pub source: Above,
    pub value: fn(&App, &T) -> String,
}

impl<T> Clone for Inherited<T> {
    fn clone(&self) -> Inherited<T> {
        *self
    }
}

impl<T> Copy for Inherited<T> {}

#[derive(Clone, Copy)]
pub struct ResetOption {
    pub legend: &'static str,
    pub option: &'static str,
    pub description: &'static str,
}

pub struct SettingSpec<T: SettingsTarget> {
    pub setting: T::Key,
    pub label: &'static str,
    pub title: Option<&'static str>,
    pub choice_labels: ChoiceLabels,
    pub descriptions: Option<&'static [(&'static str, &'static str)]>,
    /// The default, if the schema has none. It is left out of the file.
    pub omitted_default: Option<Plain>,
    pub inherited: Option<Inherited<T>>,
    pub absent_text: Option<fn(&App, &T) -> Option<String>>,
    pub reset: Option<ResetOption>,
    pub choices: Option<fn(&App, &T) -> Vec<String>>,
    pub no_choices_explanation: Option<Explanation>,
    pub at_ends: EndBehavior,
    pub store_with: Option<fn(&mut App, &T, Option<Data>)>,
    pub max_length: usize,
    /// The value to assume if there is none. It is still written if someone chooses it.
    pub fallback: Option<Plain>,
    pub none_label: Option<&'static str>,
    pub taken_names: Option<fn(&App, &T) -> Vec<String>>,
    pub prompt_initial: Option<fn(&App, &T) -> String>,
    pub build_with: Option<fn(&App, &T) -> Field>,
}

impl<T: SettingsTarget> Clone for SettingSpec<T> {
    fn clone(&self) -> SettingSpec<T> {
        *self
    }
}

impl<T: SettingsTarget> Copy for SettingSpec<T> {}

impl<T: SettingsTarget> SettingSpec<T> {
    pub const fn new(setting: T::Key, label: &'static str) -> SettingSpec<T> {
        SettingSpec {
            setting,
            label,
            title: None,
            choice_labels: ChoiceLabels::AsStored,
            descriptions: None,
            omitted_default: None,
            inherited: None,
            absent_text: None,
            reset: None,
            choices: None,
            no_choices_explanation: None,
            at_ends: EndBehavior::Stop,
            store_with: None,
            max_length: MAX_NAME_LENGTH as usize,
            fallback: None,
            none_label: None,
            taken_names: None,
            prompt_initial: None,
            build_with: None,
        }
    }

    /// The spec of a setting its object's row describes: only how its page draws it, the row giving its label, its
    /// choices, its default and its value from above.
    pub const fn hints(setting: T::Key) -> SettingSpec<T> {
        SettingSpec::new(setting, "")
    }

    /// None removes the setting.
    pub fn store(&self, app: &mut App, target: &T, value: Option<Data>) {
        match self.store_with {
            Some(store) => store(app, target, value),
            None => target.write(app, self.setting, value),
        }
    }

    pub fn title(&self) -> &'static str {
        self.title.unwrap_or(self.label)
    }
}
