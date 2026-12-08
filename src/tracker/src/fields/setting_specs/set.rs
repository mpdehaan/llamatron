// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Specs for the settings of the set.

use llamatron_model::file::data::Data;
use llamatron_model::objects::setlist::SetField;
use llamatron_names::characters;
use llamatron_strings::{marks, messages};

use crate::document::settings::mode_name;
use crate::fields::field::{ChoiceField, Edit, Field};
use crate::fields::question::Question;
use crate::fields::row_facts::RowFacts;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{SettingsTarget, TheSet};
use crate::page_core::app::App;
use crate::pages::set::notes_page::NotesPage;

pub static SETTINGS: &[SettingSpec<TheSet>] = &[
    SettingSpec::hints(SetField::Title),
    SettingSpec::hints(SetField::Author),
    SettingSpec::hints(SetField::Description),
    SettingSpec {
        build_with: Some(notes_field),
        ..SettingSpec::hints(SetField::Notes)
    },
    SettingSpec::hints(SetField::Protected),
    SettingSpec::hints(SetField::OctaveLabels),
    SettingSpec {
        build_with: Some(visualizer_field),
        ..SettingSpec::hints(SetField::Visualizer)
    },
    SettingSpec {
        build_with: Some(hidden_visualizers_field),
        ..SettingSpec::hints(SetField::HiddenVisualizers)
    },
    SettingSpec::hints(SetField::DefaultFollowAction),
    SettingSpec::hints(SetField::DefaultDrumOctave),
    SettingSpec::hints(SetField::DefaultOctave),
    SettingSpec::hints(SetField::StepSize),
];

fn open_notes(app: &mut App) {
    let editing = true;
    let page = NotesPage::new(app, editing);
    app.show_page(Box::new(page));
    app.say(messages::MSG_EDITING);
}

fn notes_field(app: &App, _set: &TheSet) -> Field {
    let notes = app.document.setlist().notes().unwrap_or_default();
    let first = notes.split(characters::NEWLINE).next().unwrap_or("").trim();
    let shown = if first.is_empty() {
        marks::MSG_NONE_SHOWN
    } else {
        first
    };
    Field::opener(label_of(SetField::Notes), shown).on_open(open_notes)
}

fn change_visualizer(app: &mut App, change: &Edit) {
    let Edit::Choice(chosen) = change else {
        return;
    };
    let value = Some(Data::text(chosen));
    TheSet.write(app, SetField::Visualizer, value);
}

fn clear_visualizer(app: &mut App) {
    TheSet.write(app, SetField::Visualizer, None);
}

fn visualizer_field(app: &App, _set: &TheSet) -> Field {
    let written = app.document.setlist().visualizer();
    let current = written.as_deref();
    let first = marks::MSG_NONE_SHOWN;
    let mut choices = vec![first.to_string()];
    let mut names = vec![first.to_string()];
    for name in facts_of(app, SetField::Visualizer)
        .choice_values()
        .unwrap_or_default()
    {
        names.push(mode_name(&name));
        choices.push(name);
    }
    let made = ChoiceField {
        label: label_of(SetField::Visualizer),
        choices,
        names: Some(names),
        current: current.unwrap_or(first),
        shown: Some(current.map_or(first.to_string(), mode_name)),
        leaves_out: Some(first),
        ..ChoiceField::default()
    };
    Field::choice(made)
        .on_change(change_visualizer)
        .on_clear(clear_visualizer)
}

fn hidden_visualizers_question(app: &App) -> Question {
    let options = facts_of(app, SetField::HiddenVisualizers)
        .choice_values()
        .unwrap_or_default();
    let names = options.iter().map(|name| mode_name(name)).collect();
    Question::Many {
        title: label_of(SetField::HiddenVisualizers).to_string(),
        options,
        names,
        picked: app
            .document
            .setlist()
            .hidden_visualizers()
            .unwrap_or_default(),
    }
}

fn change_hidden_visualizers(app: &mut App, change: &Edit) {
    let Edit::Picked(picked) = change else {
        return;
    };
    let names = picked.iter().map(|name| Data::text(name)).collect();
    let value = (!picked.is_empty()).then_some(Data::List(names));
    TheSet.write(app, SetField::HiddenVisualizers, value);
}

fn hidden_visualizers_field(app: &App, _set: &TheSet) -> Field {
    let hidden = app
        .document
        .setlist()
        .hidden_visualizers()
        .unwrap_or_default();
    let mut names = Vec::new();
    for name in &hidden {
        names.push(mode_name(name));
    }
    let shown = if names.is_empty() {
        marks::MSG_NONE_SHOWN.to_string()
    } else {
        names.join(messages::MSG_LIST_JOIN)
    };
    Field::picker(label_of(SetField::HiddenVisualizers), &shown)
        .with_question(hidden_visualizers_question)
        .on_change(change_hidden_visualizers)
}

fn facts_of(app: &App, field: SetField) -> RowFacts {
    let set = app.document.setlist();
    RowFacts::of(&field.row(), set, &(), &set.with_settings_only())
}

/// A field's label on the set's page.
fn label_of(field: SetField) -> &'static str {
    field.row().label
}
