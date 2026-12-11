// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Describes how a page draws a setting its own way, beyond what the setting's row says.

use llamatron_core::data::Data;
use llamatron_strings::spoken::as_words;

use crate::document::settings::named_in;
use crate::fields::field::{EndBehavior, Explanation, Field};
use crate::fields::settings_target::SettingsTarget;
use crate::prelude::*;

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

#[derive(Clone, Copy)]
pub struct ResetOption {
    pub legend: &'static str,
    pub option: &'static str,
    pub description: &'static str,
}

pub struct SettingSpec<T: SettingsTarget> {
    pub setting: T::SettingId,
    pub title: Option<&'static str>,
    pub choice_labels: ChoiceLabels,
    pub descriptions: Option<fn(&str) -> Option<&'static str>>,
    pub reset: Option<ResetOption>,
    pub no_choices_explanation: Option<Explanation>,
    pub at_ends: EndBehavior,
    pub store_with: Option<fn(&mut App, &T, Option<Data>)>,
    pub none_label: Option<&'static str>,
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
    /// The spec of a setting its object's row describes: only how its page draws it, the row giving its label, its
    /// choices, its default and its value from above.
    pub const fn hints(setting: T::SettingId) -> SettingSpec<T> {
        SettingSpec {
            setting,
            title: None,
            choice_labels: ChoiceLabels::AsStored,
            descriptions: None,
            reset: None,
            no_choices_explanation: None,
            at_ends: EndBehavior::Stop,
            store_with: None,
            none_label: None,
            prompt_initial: None,
            build_with: None,
        }
    }

    /// The spec of a shape's length, its first choice the whole span it takes with the length left out.
    pub const fn whole_span(setting: T::SettingId) -> SettingSpec<T> {
        SettingSpec { none_label: Some(labels::MSG_WHOLE_SPAN), ..SettingSpec::hints(setting) }
    }

    /// None removes the setting.
    pub fn store(&self, app: &mut App, target: &T, value: Option<Data>) {
        match self.store_with {
            Some(store) => store(app, target, value),
            None => target.write(app, self.setting, value),
        }
    }
}
