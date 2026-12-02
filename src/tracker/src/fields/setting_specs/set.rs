// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the set's own settings are shown: what the set is, its title, author, description and notes and whether it is
//! protected; how it shows, its octave labels and visualizers; and what a new clip, note or step takes unless it sets
//! its own.

use llamatron_model::file::data::Data;
use llamatron_model::objects::song::sensible_visualizer;
use llamatron_model::schema::tables::defaults;
use llamatron_model::schema::tables::file_format::{
    SetlistSetting, STEP_SIZE_CHOICES, VISUALIZER_NAMES,
};
use llamatron_model::schema::tables::limits::{MAX_OCTAVE, MIN_OCTAVE};
use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::characters;
use llamatron_strings::{labels, legends, marks, messages};

use crate::document::settings::{
    choice_of, hidden_visualizers, mode_name, shown_octave, text_of, whole_of,
};
use crate::fields::field::{ChoiceField, Edit, Field, NumberField};
use crate::fields::owner::{Owner, TheSet};
use crate::fields::question::Question;
use crate::fields::setting_spec::{ChoiceLabels, SettingSpec};
use crate::page_core::app::App;
use crate::pages::set::notes_page::NotesPage;

pub static SETTINGS: &[SettingSpec<TheSet>] = &[
    SettingSpec::of(SetlistSetting::TITLE, labels::MSG_TITLE_LABEL),
    SettingSpec::of(SetlistSetting::AUTHOR, labels::MSG_AUTHOR_LABEL),
    SettingSpec::of(SetlistSetting::DESCRIPTION, labels::MSG_DESCRIPTION_LABEL),
    SettingSpec {
        build_with: Some(notes_field),
        ..SettingSpec::of(SetlistSetting::NOTES, labels::MSG_NOTES_LABEL)
    },
    SettingSpec::of(SetlistSetting::PROTECTED, labels::MSG_PROTECTED_LABEL),
    SettingSpec {
        choice_labels: ChoiceLabels::Table(labels::MSG_OCTAVE_LABEL_NAMES),
        fallback: Some(Plain::Text(defaults::DEFAULT_OCTAVE_LABELS)),
        ..SettingSpec::of(
            SetlistSetting::OCTAVE_LABELS,
            labels::MSG_OCTAVE_LABELS_LABEL,
        )
    },
    SettingSpec {
        build_with: Some(visualizer_field),
        ..SettingSpec::of(SetlistSetting::VISUALIZER, labels::MSG_VISUALIZER_LABEL)
    },
    SettingSpec {
        build_with: Some(hidden_visualizers_field),
        ..SettingSpec::of(
            SetlistSetting::HIDDEN_VISUALIZERS,
            labels::MSG_HIDE_VISUALIZERS_LABEL,
        )
    },
    SettingSpec {
        choice_labels: ChoiceLabels::Table(labels::MSG_FOLLOW_ACTION_NAMES),
        fallback: Some(Plain::Text(defaults::DEFAULT_FOLLOW_ACTION)),
        ..SettingSpec::of(
            SetlistSetting::DEFAULT_FOLLOW_ACTION,
            labels::MSG_DEFAULT_FOLLOW_ACTION_LABEL,
        )
    },
    SettingSpec {
        build_with: Some(default_drum_octave_field),
        ..SettingSpec::of(
            SetlistSetting::DEFAULT_DRUM_OCTAVE,
            labels::MSG_DEFAULT_DRUM_OCTAVE_LABEL,
        )
    },
    SettingSpec {
        build_with: Some(default_octave_field),
        ..SettingSpec::of(
            SetlistSetting::DEFAULT_OCTAVE,
            labels::MSG_DEFAULT_OCTAVE_LABEL,
        )
    },
    SettingSpec {
        build_with: Some(step_size_field),
        ..SettingSpec::of(SetlistSetting::STEP_SIZE, labels::MSG_STEP_SIZE_LABEL)
    },
];

/// ENTER on the Notes: the notes opened to edit.
fn open_notes(app: &mut App) {
    let editing = true;
    let page = NotesPage::new(app, editing);
    app.show_page(Box::new(page));
    app.say(messages::MSG_EDITING);
}

/// The set's Notes, shown by their first line, which ENTER opens to edit.
fn notes_field(app: &App, _set: &TheSet) -> Field {
    let notes = text_of(app.document.get_setlist(), SetlistSetting::NOTES);
    let first = notes.split(characters::NEWLINE).next().unwrap_or("").trim();
    let shown = if first.is_empty() {
        marks::MSG_NONE_SHOWN
    } else {
        first
    };
    Field::custom(labels::MSG_NOTES_LABEL, shown)
        .with_enter(legends::What::EDIT)
        .on_open(open_notes)
}

/// The set's visualizer chosen.
fn change_visualizer(app: &mut App, change: &Edit) {
    let Edit::Choice(chosen) = change else {
        return;
    };
    let value = Some(Data::text(chosen));
    TheSet.write(app, SetlistSetting::VISUALIZER, sensible_visualizer(value));
}

/// (none) chosen, which takes the set's visualizer out.
fn take_out_visualizer(app: &mut App) {
    TheSet.write(app, SetlistSetting::VISUALIZER, sensible_visualizer(None));
}

/// The set's visualizer, none first, each mode shown by its name.
fn visualizer_field(app: &App, set: &TheSet) -> Field {
    let written = set.stored_value(&app.document, SetlistSetting::VISUALIZER);
    let current = written.and_then(Data::as_str);
    let first = marks::MSG_NONE_SHOWN;
    let mut choices = vec![first.to_string()];
    let mut names = vec![first.to_string()];
    for name in VISUALIZER_NAMES {
        choices.push(name.to_string());
        names.push(mode_name(name));
    }
    let made = ChoiceField {
        label: labels::MSG_VISUALIZER_LABEL,
        choices,
        current: current.unwrap_or(first),
        shown: Some(current.map_or(first.to_string(), mode_name)),
        leaves_out: Some(first),
    };
    Field::choice(made)
        .with_choice_labels(names)
        .on_change(change_visualizer)
        .on_clear(take_out_visualizer)
}

/// The picker of the modes the visualizer key leaves out, in a list where each can be on or off.
fn hidden_visualizers_question(app: &App) -> Question {
    let mut options = Vec::new();
    let mut names = Vec::new();
    for name in VISUALIZER_NAMES {
        options.push(name.to_string());
        names.push(mode_name(name));
    }
    Question::Many {
        title: labels::MSG_HIDE_VISUALIZERS_LABEL.to_string(),
        options,
        names,
        picked: hidden_visualizers(app.document.get_setlist()),
    }
}

/// The modes the visualizer key leaves out, picked together, none leaving the setting out of the file.
fn change_hidden_visualizers(app: &mut App, change: &Edit) {
    let Edit::Picked(picked) = change else {
        return;
    };
    let names = picked.iter().map(|name| Data::text(name)).collect();
    let value = (!picked.is_empty()).then_some(Data::List(names));
    TheSet.write(app, SetlistSetting::HIDDEN_VISUALIZERS, value);
}

/// The modes the visualizer key leaves out, shown by their names, or none.
fn hidden_visualizers_field(app: &App, _set: &TheSet) -> Field {
    let hidden = hidden_visualizers(app.document.get_setlist());
    let mut names = Vec::new();
    for name in &hidden {
        names.push(mode_name(name));
    }
    let shown = if names.is_empty() {
        marks::MSG_NONE_SHOWN.to_string()
    } else {
        names.join(messages::MSG_LIST_JOIN)
    };
    Field::custom(labels::MSG_HIDE_VISUALIZERS_LABEL, &shown)
        .with_picker()
        .with_question(hidden_visualizers_question)
        .on_change(change_hidden_visualizers)
}

/// A default octave: its setting, its label, and the value it has where the set names none.
#[derive(Clone, Copy)]
struct DefaultOctave {
    setting: &'static str,
    label: &'static str,
    default: i64,
}

/// A default octave stepped, as the set's octave labels show it.
fn change_default_octave(app: &mut App, octave: DefaultOctave, change: &Edit) {
    let Edit::Number(shown) = change else {
        return;
    };
    let stepped = shown - shown_octave(app.document.get_setlist(), 0);
    TheSet.write(app, octave.setting, Some(Data::whole(stepped)));
}

impl DefaultOctave {
    /// The default octave as a number in the set's octave labels, stepped within the octaves and never typed.
    fn field(self, app: &App) -> Field {
        let setlist = app.document.get_setlist();
        let shown = |octave| shown_octave(setlist, octave);
        let held = whole_of(setlist, self.setting, self.default);
        let made = NumberField {
            label: self.label,
            number: Some(shown(held)),
            lowest: Some(shown(MIN_OCTAVE)),
            highest: Some(shown(MAX_OCTAVE)),
            start: shown(self.default),
            shown: None,
            ..NumberField::default()
        };
        Field::number(made)
            .steps_only()
            .on_change(move |app, change| change_default_octave(app, self, change))
    }
}

fn default_drum_octave_field(app: &App, _set: &TheSet) -> Field {
    let octave = DefaultOctave {
        setting: SetlistSetting::DEFAULT_DRUM_OCTAVE,
        label: labels::MSG_DEFAULT_DRUM_OCTAVE_LABEL,
        default: defaults::DEFAULT_DRUM_OCTAVE,
    };
    octave.field(app)
}

fn default_octave_field(app: &App, _set: &TheSet) -> Field {
    let octave = DefaultOctave {
        setting: SetlistSetting::DEFAULT_OCTAVE,
        label: labels::MSG_DEFAULT_OCTAVE_LABEL,
        default: defaults::DEFAULT_OCTAVE,
    };
    octave.field(app)
}

/// The set's step size, one of the step sizes.
fn step_size_field(app: &App, _set: &TheSet) -> Field {
    let setlist = app.document.get_setlist();
    let step_size = choice_of(
        setlist,
        SetlistSetting::STEP_SIZE,
        defaults::DEFAULT_STEP_SIZE,
    );
    let mut choices = Vec::new();
    for choice in STEP_SIZE_CHOICES {
        choices.push(choice.to_string());
    }
    let made = ChoiceField {
        label: labels::MSG_STEP_SIZE_LABEL,
        choices,
        current: &step_size,
        ..ChoiceField::default()
    };
    Field::choice(made)
}
