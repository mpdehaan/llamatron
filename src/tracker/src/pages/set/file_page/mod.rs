// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The File/Global page in two tabs: File, the set's own
//! settings, General and Defaults side by side, and Global, the settings of the config file for every set; its buttons
//! New, Open, Save and Save As; and under them where the set's file is, where the current song exports, and where the
//! config file is.

use llamatron_names::file_format::SetlistSetting;
use llamatron_names::{fill, page_names};
use llamatron_strings::{labels, legends, marks, messages, named};

use crate::document::settings::named_in;
use crate::document::Document;
use crate::fields::field::{ChoiceField, Edit, Field};
use crate::fields::owner::TheSet;
use crate::fields::tab_box::{Tab, TabColumn};
use crate::fields::{layout, ButtonLayout, ColumnLayout, PageLayout, SettingsPage};
use crate::keybindings::{FilePage as Keys, KeyClass};
use crate::page_core::app::App;
use crate::page_core::everywhere::shown_path;
use crate::page_core::page::{Identity, Named};
use crate::preferences::{Preferences, TrackInstrumentDefault};
use crate::screen::drawing::Style;
use crate::screen::text::Text;
use crate::screen::themes::{self, Color};

pub struct FilePage;

/// The instrument a new track gets, chosen, written to the config file's settings.
fn change_track_instrument_default(app: &mut App, change: &Edit) {
    let Edit::Choice(chosen) = change else {
        return;
    };
    let Some(chosen) = TrackInstrumentDefault::of_word(chosen) else {
        return;
    };
    if let Err(problem) = app.preferences.set_track_instrument_default(chosen) {
        app.refuse(&problem);
    }
}

/// The Save button: the set saved, and the config file with it, since it holds the Global tab's settings.
fn save_with_config(app: &mut App) {
    crate::page_core::everywhere::save(app, None);
    save_config(app);
}

/// The Save As button: the set saved under a name asked for, and the config file with it.
fn save_as_with_config(app: &mut App) {
    crate::page_core::everywhere::save_as(app, None);
    save_config(app);
}

/// Where the set's exports go, as the File page says it: beside the set, named for it and its current song, or that the
/// set is saved first.
fn exports_note(document: &Document) -> String {
    let Some(path) = document.get_path() else {
        return marks::MSG_EXPORTS_AFTER_SAVING.to_string();
    };
    let directory = path
        .parent()
        .map(|parent| shown_path(&parent.to_string_lossy()))
        .filter(|parent| !parent.is_empty())
        .unwrap_or_else(|| page_names::THIS_FOLDER.to_string());
    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_default();
    let prefix = format!("{directory}/{stem}_{}", document.get_current_song_name());
    named(
        marks::MSG_EXPORTS_BESIDE,
        &[(fill::PREFIX, prefix.as_str().into())],
    )
}

/// The File tab's General column: what the set is, and how it shows. Octave labels say how the set's notes show, so
/// they stand with the set's other ways of showing.
fn general_column() -> ColumnLayout {
    let fields = vec![
        layout::FieldLayout::of(SetlistSetting::TITLE),
        layout::FieldLayout::of(SetlistSetting::AUTHOR),
        layout::FieldLayout::of(SetlistSetting::DESCRIPTION),
        layout::FieldLayout::of(SetlistSetting::NOTES),
        layout::FieldLayout::of(SetlistSetting::PROTECTED),
        layout::FieldLayout::of(SetlistSetting::OCTAVE_LABELS),
        layout::FieldLayout::of(SetlistSetting::VISUALIZER),
        layout::FieldLayout::of(SetlistSetting::HIDDEN_VISUALIZERS),
    ];
    ColumnLayout {
        heading: Some(labels::MSG_GENERAL_HEADING),
        fields,
    }
}

/// The File tab's Defaults column: what a new clip, note or step takes unless it sets its own.
fn defaults_column() -> ColumnLayout {
    let fields = vec![
        layout::FieldLayout::of(SetlistSetting::DEFAULT_FOLLOW_ACTION),
        layout::FieldLayout::of(SetlistSetting::DEFAULT_DRUM_OCTAVE),
        layout::FieldLayout::of(SetlistSetting::DEFAULT_OCTAVE),
        layout::FieldLayout::of(SetlistSetting::STEP_SIZE),
    ];
    ColumnLayout {
        heading: Some(labels::MSG_DEFAULTS_HEADING),
        fields,
    }
}

/// The page's buttons: New, Open, Save and Save As.
fn buttons() -> Vec<ButtonLayout<TheSet>> {
    let new_set = ButtonLayout {
        face: Field::button(labels::MSG_NEW_SET_BUTTON, "", legends::MSG_NEW_WHAT),
        press: |app, _| app.new_set(),
    };
    let open = ButtonLayout {
        face: Field::button(
            labels::PageName::OPEN,
            Keys::OPEN_SET.name,
            Keys::OPEN_SET.what,
        ),
        press: |app, _| app.open_set(),
    };
    let save = ButtonLayout {
        face: Field::button(labels::PageName::SAVE, Keys::SAVE.name, Keys::SAVE.what),
        press: |app, _| save_with_config(app),
    };
    let save_as = ButtonLayout {
        face: Field::button(labels::MSG_SAVE_AS_BUTTON, "", legends::MSG_SAVE_AS_WHAT),
        press: |app, _| save_as_with_config(app),
    };
    vec![new_set, open, save, save_as]
}

impl FilePage {
    /// The Global tab's fields: the config file's settings.
    fn global_fields(&self, app: &App) -> Vec<Field> {
        use crate::preferences::TrackInstrumentDefault;
        // FluidSynth is offered only where it is installed.
        let offered: Vec<TrackInstrumentDefault> = TrackInstrumentDefault::ALL
            .into_iter()
            .filter(|choice| {
                *choice != TrackInstrumentDefault::FluidSynth || app.fluidsynth_installed
            })
            .collect();
        let words: Vec<String> = offered
            .iter()
            .map(|choice| choice.word().to_string())
            .collect();
        let current = app
            .preferences
            .track_instrument_default(app.fluidsynth_installed)
            .word();
        let mut field = Field::choice(ChoiceField {
            label: labels::MSG_TRACK_INSTRUMENT_DEFAULT_LABEL,
            choices: words.clone(),
            current,
            shown: Some(named_in(
                labels::MSG_TRACK_INSTRUMENT_DEFAULT_NAMES,
                current,
            )),
            ..ChoiceField::default()
        });
        field = field.with_choice_labels(
            words
                .iter()
                .map(|word| named_in(labels::MSG_TRACK_INSTRUMENT_DEFAULT_NAMES, word))
                .collect(),
        );
        vec![field.on_change(change_track_instrument_default)]
    }
}

/// Write the config file, refusing with why where it cannot be written.
fn save_config(app: &mut App) {
    if let Err(problem) = app.preferences.save() {
        app.refuse(&problem);
    }
}

impl Named for FilePage {
    fn name(&self) -> &'static str {
        "FilePage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for FilePage {
    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::FILE.to_string()]
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::SET_FILE)
    }
}

impl SettingsPage for FilePage {
    type Owner = TheSet;

    fn owner(&self) -> TheSet {
        TheSet
    }

    fn layout(&self, app: &App) -> PageLayout<TheSet> {
        let file = layout::TabLayout::Columns {
            label: labels::MSG_FILE_TAB,
            columns: vec![general_column(), defaults_column()],
        };
        let global = Tab::new(
            labels::MSG_GLOBAL_TAB,
            vec![TabColumn::new(None, self.global_fields(app))],
        );
        PageLayout {
            tabs: vec![file, layout::TabLayout::Custom(global)],
            buttons: buttons(),
            ..PageLayout::default()
        }
    }

    fn remarks(&self, app: &App, _width: usize) -> Vec<Text> {
        let document = &app.document;
        let path = document
            .get_path()
            .map_or(marks::MSG_NOT_SAVED_YET.to_string(), |path| {
                shown_path(&path.to_string_lossy())
            });
        let exports = exports_note(document);
        let config = Preferences::config_path()
            .map_or(String::new(), |path| shown_path(&path.to_string_lossy()));
        vec![
            Text::styled(
                &named(
                    messages::MSG_FILE_NOTE,
                    &[(fill::PATH, path.as_str().into())],
                ),
                Style::DIM,
            ),
            Text::styled(
                &named(
                    messages::MSG_EXPORTS_NOTE,
                    &[(fill::WHERE, exports.as_str().into())],
                ),
                Style::DIM,
            ),
            Text::styled(
                &named(
                    messages::MSG_CONFIG_NOTE,
                    &[(fill::PATH, config.as_str().into())],
                ),
                Style::DIM,
            ),
        ]
    }
}

#[cfg(test)]
mod tests;
