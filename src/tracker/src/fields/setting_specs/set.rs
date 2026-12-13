// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Specs for the settings of the set.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::setting::SettingId;
use llamatron_model::objects::setlist;
use llamatron_session::document::settings::mode_name;
use llamatron_strings::{characters, messages};

use crate::fields::field::{Edit, Field};
use crate::fields::question::Question;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{SetRef, SettingsTarget};
use crate::pages::set::notes_page::NotesPage;
use crate::prelude::*;

pub(crate) static SETTINGS: &[SettingSpec<SetRef>] = &[
    SettingSpec { build_with: Some(notes_field), ..SettingSpec::hints(setlist::NOTES.id()) },
    SettingSpec {
        build_with: Some(hidden_visualizers_field),
        ..SettingSpec::hints(setlist::HIDDEN_VISUALIZERS.id())
    },
];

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

fn hidden_visualizers_question(app: &App) -> Question {
    let options = choice_values(app, setlist::HIDDEN_VISUALIZERS.id());
    let names = options.iter().map(|name| mode_name(name)).collect();
    Question::Many {
        title: setlist::HIDDEN_VISUALIZERS.label().to_string(),
        options,
        names,
        picked: hidden_visualizers(app),
    }
}

fn change_hidden_visualizers(app: &mut App, change: &Edit) {
    let Edit::Picked(picked) = change else {
        return;
    };
    let names = picked.iter().map(|name| Data::text(name)).collect();
    let value = (!picked.is_empty()).then_some(Data::List(names));
    SetRef.write(app, setlist::HIDDEN_VISUALIZERS.id(), value);
}

fn hidden_visualizers_field(app: &App, _set: &SetRef) -> Field {
    let names: Vec<String> = hidden_visualizers(app).iter().map(|name| mode_name(name)).collect();
    let shown = if names.is_empty() {
        marks::MSG_NONE_SHOWN.to_string()
    } else {
        names.join(messages::MSG_LIST_JOIN)
    };
    Field::picker(setlist::HIDDEN_VISUALIZERS.label(), &shown)
        .with_question(hidden_visualizers_question)
        .on_change(change_hidden_visualizers)
}

/// The visualizers the set leaves out, by their words.
fn hidden_visualizers(app: &App) -> Vec<String> {
    app.session.document.setlist().own(&setlist::HIDDEN_VISUALIZERS).unwrap_or_default()
}

/// The values a setting of the set is chosen from, in its row's order.
fn choice_values(app: &App, setting: SettingId) -> Vec<String> {
    let facts = SetRef.row_facts(&app.session.document, setting);
    facts.as_ref().and_then(ResolvedRow::choice_values).unwrap_or_default()
}
