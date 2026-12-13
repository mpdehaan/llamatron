// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Specs for the settings of the set.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::word::ClosedSet;
use llamatron_model::objects::setlist;
use llamatron_session::document::settings::mode_name;
use llamatron_strings::{characters, messages};

use crate::fields::field::{ChoiceField, Edit, Field};
use crate::fields::question::Question;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{SetRef, SettingsTarget};
use crate::pages::set::notes_page::NotesPage;
use crate::prelude::*;

pub(crate) static SETTINGS: &[SettingSpec<SetRef>] = &[
    SettingSpec { build_with: Some(notes_field), ..SettingSpec::hints(setlist::NOTES.id()) },
    SettingSpec {
        build_with: Some(visualizer_field),
        ..SettingSpec::hints(setlist::VISUALIZER.id())
    },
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

fn change_visualizer(app: &mut App, change: &Edit) {
    let Edit::Choice(chosen) = change else {
        return;
    };
    let value = Some(Data::text(chosen));
    SetRef.write(app, setlist::VISUALIZER.id(), value);
}

fn clear_visualizer(app: &mut App) {
    SetRef.write(app, setlist::VISUALIZER.id(), None);
}

fn visualizer_field(app: &App, _set: &SetRef) -> Field {
    let current = app.session.document.setlist().own(&setlist::VISUALIZER).map(ClosedSet::word);
    let first = marks::MSG_NONE_SHOWN;
    let mut choices = vec![first.to_string()];
    let mut names = vec![first.to_string()];
    for name in choice_values(app, setlist::VISUALIZER.id()) {
        names.push(mode_name(&name));
        choices.push(name);
    }
    let made = ChoiceField {
        label: setlist::VISUALIZER.label(),
        title: None,
        choices,
        names: Some(names),
        current: current.unwrap_or(first),
        shown: Some(current.map_or(first.to_string(), mode_name)),
        leaves_out: Some(first),
        ..ChoiceField::default()
    };
    Field::choice(made).on_change(change_visualizer).on_clear(clear_visualizer)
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
