// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The File/Global page, which edits the set's settings.

use llamatron_names::file_format::SetlistSetting;
use llamatron_names::{fill, page_names};
use llamatron_strings::{labels, legends, marks, messages, named};

use crate::document::Document;
use crate::fields::field::Field;
use crate::fields::settings_target::TheSet;
use crate::fields::{layout, ButtonLayout, ColumnLayout, PageLayout, SettingsPage};
use crate::keybindings::{FilePage as Keys, KeyClass};
use crate::page_core::app::App;
use crate::page_core::everywhere::{save, save_as, shown_path};
use crate::page_core::page::{Identity, Named};
use crate::screen::drawing::Style;
use crate::screen::text::Text;
use crate::screen::themes::{self, Color};

pub struct FilePage;

fn exports_note(document: &Document) -> String {
    let Some(path) = document.path() else {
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
    let prefix = format!("{directory}/{stem}_{}", document.current_song_name());
    named(
        marks::MSG_EXPORTS_BESIDE,
        &[(fill::PREFIX, prefix.as_str().into())],
    )
}

fn general_column() -> ColumnLayout {
    let fields = vec![
        layout::FieldLayout::new(SetlistSetting::TITLE),
        layout::FieldLayout::new(SetlistSetting::AUTHOR),
        layout::FieldLayout::new(SetlistSetting::DESCRIPTION),
        layout::FieldLayout::new(SetlistSetting::NOTES),
        layout::FieldLayout::new(SetlistSetting::PROTECTED),
        layout::FieldLayout::new(SetlistSetting::OCTAVE_LABELS),
        layout::FieldLayout::new(SetlistSetting::VISUALIZER),
        layout::FieldLayout::new(SetlistSetting::HIDDEN_VISUALIZERS),
    ];
    ColumnLayout {
        heading: Some(labels::MSG_GENERAL_HEADING),
        fields,
    }
}

fn defaults_column() -> ColumnLayout {
    let fields = vec![
        layout::FieldLayout::new(SetlistSetting::DEFAULT_FOLLOW_ACTION),
        layout::FieldLayout::new(SetlistSetting::DEFAULT_DRUM_OCTAVE),
        layout::FieldLayout::new(SetlistSetting::DEFAULT_OCTAVE),
        layout::FieldLayout::new(SetlistSetting::STEP_SIZE),
    ];
    ColumnLayout {
        heading: Some(labels::MSG_DEFAULTS_HEADING),
        fields,
    }
}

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
    let save_set = ButtonLayout {
        face: Field::button(labels::PageName::SAVE, Keys::SAVE.name, Keys::SAVE.what),
        press: |app, _| save(app, None),
    };
    let save_set_as = ButtonLayout {
        face: Field::button(labels::MSG_SAVE_AS_BUTTON, "", legends::MSG_SAVE_AS_WHAT),
        press: |app, _| save_as(app, None),
    };
    vec![new_set, open, save_set, save_set_as]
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
    type Target = TheSet;

    fn target(&self) -> TheSet {
        TheSet
    }

    fn layout(&self, _app: &App) -> PageLayout<TheSet> {
        let file = layout::TabLayout::Columns {
            label: labels::MSG_FILE_TAB,
            columns: vec![general_column(), defaults_column()],
        };
        PageLayout {
            tabs: vec![file],
            buttons: buttons(),
            ..PageLayout::default()
        }
    }

    fn remarks(&self, app: &App, _width: usize) -> Vec<Text> {
        let document = &app.document;
        let path = document
            .path()
            .map_or(marks::MSG_NOT_SAVED_YET.to_string(), |path| {
                shown_path(&path.to_string_lossy())
            });
        let exports = exports_note(document);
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
        ]
    }
}

#[cfg(test)]
mod tests;
