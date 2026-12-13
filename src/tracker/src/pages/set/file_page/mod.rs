// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The File/Global page, which edits the set's settings.

use llamatron_core::editing::described::HasLayout as _;
use llamatron_model::objects::setlist::Setlist;
use llamatron_session::document::addresses::SetRef;
use llamatron_session::document::Document;
use llamatron_session::drawing::Styles;
use llamatron_strings::{legends, messages};

use crate::constants::pages;
use crate::fields::field::Field;
use crate::fields::{ButtonLayout, PageLayout, SettingsPage, TabLayout};
use crate::keybindings::{FilePage as Keys, KeyClass};
use crate::page_core::everywhere::{save, save_as, shown_path};
use crate::page_core::page::{HasKeyClass, Identity};
use crate::prelude::*;
use crate::screen::themes::{self, Color};

pub(crate) struct FilePage;

fn exports_note(document: &Document) -> String {
    let Some(path) = document.path() else {
        return marks::MSG_EXPORTS_AFTER_SAVING.to_string();
    };
    let directory = path
        .parent()
        .map(|parent| shown_path(&parent.to_string_lossy()))
        .filter(|parent| !parent.is_empty())
        .unwrap_or_else(|| pages::THIS_FOLDER.to_string());
    let stem = path.file_stem().map(|stem| stem.to_string_lossy().to_string()).unwrap_or_default();
    let prefix = format!("{directory}/{stem}_{}", document.current_song_name());
    named(marks::MSG_EXPORTS_BESIDE, &[(fill::PREFIX, prefix.as_str().into())])
}

fn buttons() -> Vec<ButtonLayout<SetRef>> {
    let new_set = ButtonLayout {
        face: Field::button(labels::MSG_NEW_SET_BUTTON, "", legends::MSG_NEW_WHAT),
        press: |app, _| app.new_set(),
    };
    let open = ButtonLayout {
        face: Field::button(labels::PageName::OPEN, Keys::OPEN_SET.name, Keys::OPEN_SET.what),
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

impl HasKeyClass for FilePage {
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
    type Target = SetRef;

    fn target(&self) -> SetRef {
        SetRef
    }

    fn layout(&self, _app: &App) -> PageLayout<SetRef> {
        let tabs = Setlist::layout().tab_placements().into_iter().map(TabLayout::placed).collect();
        PageLayout { tabs, buttons: buttons(), ..PageLayout::default() }
    }

    fn remarks(&self, app: &App, _width: usize) -> Vec<Text> {
        let document = &app.session.document;
        let path = document.path().map_or(marks::MSG_NOT_SAVED_YET.to_string(), |path| {
            shown_path(&path.to_string_lossy())
        });
        let exports = exports_note(document);
        vec![
            Text::styled(
                &named(messages::MSG_FILE_NOTE, &[(fill::PATH, path.as_str().into())]),
                Styles::DIM,
            ),
            Text::styled(
                &named(messages::MSG_EXPORTS_NOTE, &[(fill::WHERE, exports.as_str().into())]),
                Styles::DIM,
            ),
        ]
    }
}

#[cfg(test)]
mod tests;
