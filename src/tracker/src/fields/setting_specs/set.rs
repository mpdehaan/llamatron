// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Specs for the settings of the set.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::setlist;
use llamatron_session::document::addresses::SetRef;
use llamatron_strings::{characters, messages};

use crate::fields::field::Field;
use crate::fields::setting_spec::SettingSpec;
use crate::pages::set::notes_page::NotesPage;
use crate::prelude::*;

pub(crate) static SETTINGS: &[SettingSpec<SetRef>] =
    &[SettingSpec { build_with: Some(notes_field), ..SettingSpec::hints(setlist::NOTES.id()) }];

fn open_notes(app: &mut App) {
    let editing = true;
    let page = NotesPage::new(app, editing);
    app.show_page(Box::new(page));
    app.say(messages::MSG_EDITING);
}

fn notes_field(app: &App, _set: &SetRef) -> Field {
    let notes = app.session.document.setlist().own(&setlist::NOTES).unwrap_or_default();
    let first = notes.split(characters::NEWLINE).next().unwrap_or("").trim();
    let shown = if first.is_empty() { marks::MSG_NONE_SHOWN } else { first };
    Field::opener(setlist::NOTES.label(), shown).on_open(open_notes)
}
