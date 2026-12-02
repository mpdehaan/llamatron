// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a setting is shown and asked for, besides what the schema says of it: its label, the names of its choices, where
//! its value comes from where its target has none, what Bksp gives back, and the names it is chosen among where it names
//! something of the set. One entry a setting, for every page that shows it.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_model::schema::tables::settings::Plain;
use llamatron_strings::spoken::as_words;

use crate::document::settings::named_in;
use crate::fields::field::{EndBehavior, Explanation, Field};
use crate::fields::settings_target::SettingsTarget;
use crate::page_core::app::App;
use crate::widgets::controls::from_above::Above;

/// How a setting's choices are named on screen.
#[derive(Clone, Copy)]
pub enum ChoiceLabels {
    /// As the file writes them.
    AsStored,
    /// As the file writes them, with spaces between the words.
    Words,
    /// By a table of each choice's name.
    Table(&'static [(&'static str, &'static str)]),
}

impl ChoiceLabels {
    /// A choice as shown.
    pub fn label(self, choice: &str) -> String {
        match self {
            ChoiceLabels::AsStored => choice.to_string(),
            ChoiceLabels::Words => as_words(choice),
            ChoiceLabels::Table(table) => named_in(table, choice),
        }
    }
}

/// Where a setting's value comes from where its target has none of its own, and what that value is.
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

/// What Bksp gives back: the words the legend says it by, the picker's first row, which gives it back too, and what
/// that row is said to do, where the picker says what each row does.
#[derive(Clone, Copy)]
pub struct ResetOption {
    pub legend: &'static str,
    pub option: &'static str,
    pub description: &'static str,
}

/// One setting as its target's pages show it.
pub struct SettingSpec<T> {
    pub setting: &'static str,
    pub label: &'static str,
    /// The title of its picker or prompt, where that is not its label.
    pub title: Option<&'static str>,
    pub choice_labels: ChoiceLabels,
    /// What each choice does, said beside it in the picker.
    pub descriptions: Option<&'static [(&'static str, &'static str)]>,
    /// The value left out of the file, where the schema names none.
    pub omitted_default: Option<Plain>,
    pub inherited: Option<Inherited<T>>,
    /// What it shows in place of the value from above, where it has something else to say.
    pub absent_text: Option<fn(&App, &T) -> Option<String>>,
    pub reset: Option<ResetOption>,
    /// The names it is chosen among, where it names something of the set.
    pub choices: Option<fn(&App, &T) -> Vec<String>>,
    /// Why nothing can be chosen where nothing is offered.
    pub no_choices_explanation: Option<Explanation>,
    /// What `[` and `]` do at the ends of its choices.
    pub at_ends: EndBehavior,
    /// What storing it does, where that is more than writing it.
    pub store_with: Option<fn(&mut App, &T, Option<Data>)>,
    /// The most characters it takes, where it is typed.
    pub max_length: usize,
    /// The value it has where the file names none, which is written all the same once chosen.
    pub fallback: Option<Plain>,
    /// What the first of its choices is called, which leaves it out of the file, where it has such a choice.
    pub none_label: Option<&'static str>,
    /// The names a new name cannot be, where it is its target's name.
    pub taken_names: Option<fn(&App, &T) -> Vec<String>>,
    /// The name a new one is typed over, where that is not the name its field shows.
    pub prompt_initial: Option<fn(&App, &T) -> String>,
    /// Its field, where it is shown, stepped, asked for or stored as none of the schema's kinds is.
    pub build_with: Option<fn(&App, &T) -> Field>,
}

impl<T> Clone for SettingSpec<T> {
    fn clone(&self) -> SettingSpec<T> {
        *self
    }
}

impl<T> Copy for SettingSpec<T> {}

impl<T: SettingsTarget> SettingSpec<T> {
    /// A setting shown by its label, with nothing more to say of it than the schema does.
    pub const fn of(setting: &'static str, label: &'static str) -> SettingSpec<T> {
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

    /// Store a value of the setting for a target, or take it out of the file with None.
    pub fn store(&self, app: &mut App, target: &T, value: Option<Data>) {
        match self.store_with {
            Some(storing) => storing(app, target, value),
            None => target.write(app, self.setting, value),
        }
    }

    /// The title of the setting's picker or prompt.
    pub fn title(&self) -> &'static str {
        self.title.unwrap_or(self.label)
    }
}
