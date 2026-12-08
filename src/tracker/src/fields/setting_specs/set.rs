// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Specs for the settings of the set.

use llamatron_model::file::data::Data;
use llamatron_model::objects::setlist::{SetField, Setlist};
use llamatron_names::characters;
use llamatron_strings::{marks, messages};

use crate::document::settings::{mode_name, shown_octave};
use crate::fields::controls::number::TypedWith;
use crate::fields::field::{ChoiceField, Edit, Field, NumberField};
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
    SettingSpec {
        build_with: Some(default_drum_octave_field),
        ..SettingSpec::hints(SetField::DefaultDrumOctave)
    },
    SettingSpec {
        build_with: Some(default_octave_field),
        ..SettingSpec::hints(SetField::DefaultOctave)
    },
    SettingSpec {
        build_with: Some(step_size_field),
        ..SettingSpec::hints(SetField::StepSize)
    },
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

#[derive(Clone, Copy)]
struct DefaultOctave {
    setting: SetField,
    held: fn(&Setlist) -> i64,
}

fn change_default_octave(app: &mut App, octave: DefaultOctave, change: &Edit) {
    let Edit::Number(shown) = change else {
        return;
    };
    let octave_number = shown - shown_octave(app.document.setlist(), 0);
    TheSet.write(app, octave.setting, Some(Data::whole(octave_number)));
}

impl DefaultOctave {
    fn field(self, app: &App) -> Field {
        let setlist = app.document.setlist();
        let facts = facts_of(app, self.setting);
        let shown = |octave| shown_octave(setlist, octave);
        let held = (self.held)(setlist);
        let (lowest, highest) = facts.range.unwrap_or_default();
        let default = whole_of(facts.default.as_ref()).unwrap_or(held);
        let made = NumberField {
            label: facts.label,
            number: Some(shown(held)),
            lowest: Some(shown(lowest)),
            highest: Some(shown(highest)),
            start: shown(default),
            typed_with: TypedWith::NoKey,
            ..NumberField::default()
        };
        Field::number(made).on_change(move |app, change| change_default_octave(app, self, change))
    }
}

fn default_drum_octave_field(app: &App, _set: &TheSet) -> Field {
    let octave = DefaultOctave {
        setting: SetField::DefaultDrumOctave,
        held: Setlist::default_drum_octave,
    };
    octave.field(app)
}

fn default_octave_field(app: &App, _set: &TheSet) -> Field {
    let octave = DefaultOctave {
        setting: SetField::DefaultOctave,
        held: Setlist::default_octave,
    };
    octave.field(app)
}

fn step_size_field(app: &App, _set: &TheSet) -> Field {
    let setlist = app.document.setlist();
    let step_size = setlist.step_size_name();
    let facts = facts_of(app, SetField::StepSize);
    let choices = facts.choice_values().unwrap_or_default();
    let made = ChoiceField {
        label: facts.label,
        choices,
        current: &step_size,
        ..ChoiceField::default()
    };
    Field::choice(made)
}

/// What the set's own row says of a field.
fn facts_of(app: &App, field: SetField) -> RowFacts {
    let set = app.document.setlist();
    RowFacts::of(&field.row(), set, &(), &set.with_settings_only())
}

/// A field's label on the set's page.
fn label_of(field: SetField) -> &'static str {
    field.row().label
}

/// A plain value's whole number; None for a value that is not one.
fn whole_of(value: Option<&llamatron_description::plain::Plain>) -> Option<i64> {
    match value? {
        llamatron_description::plain::Plain::Whole(whole) => Some(*whole),
        _ => None,
    }
}
