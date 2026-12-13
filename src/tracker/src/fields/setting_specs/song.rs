// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Specs for the settings of the current song.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_model::objects::song;
use llamatron_model::values::tables::time_signature::{MAX_BEATS, MIN_BEATS, UNITS_LISTED};
use llamatron_model::values::time_signature::TimeSignature;
use llamatron_session::document::settings::{mode_name, sorted_names};
use llamatron_strings::{errors, messages};

use crate::fields::field::{ChoiceField, ChoiceStepper, Clearing, Edit, Field};
use crate::fields::question::Question;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{SettingsTarget, SongRef};
use crate::prelude::*;

pub(crate) static SETTINGS: &[SettingSpec<SongRef>] = &[
    SettingSpec {
        build_with: Some(time_signature_field),
        ..SettingSpec::hints(song::TIME_SIGNATURE.id())
    },
    SettingSpec { build_with: Some(entry_size_field), ..SettingSpec::hints(song::ENTRY_SIZE.id()) },
    SettingSpec { build_with: Some(scale_field), ..SettingSpec::hints(song::SCALE.id()) },
    SettingSpec { build_with: Some(groove_field), ..SettingSpec::hints(song::GROOVE.id()) },
    SettingSpec { build_with: Some(genre_field), ..SettingSpec::hints(song::GENRE.id()) },
    SettingSpec { build_with: Some(subgenre_field), ..SettingSpec::hints(song::SUBGENRE.id()) },
    SettingSpec {
        build_with: Some(response_field),
        ..SettingSpec::hints(song::LIVE_RESPONSIVENESS.id())
    },
    SettingSpec {
        build_with: Some(preview_field),
        ..SettingSpec::hints(song::PREVIEW_INSTRUMENT.id())
    },
    SettingSpec { build_with: Some(visualizer_field), ..SettingSpec::hints(song::VISUALIZER.id()) },
];

fn optional_name_question(title: &str, none: &str, names: Vec<String>, current: &str) -> Question {
    let mut options = vec![none.to_string()];
    options.extend(names.iter().cloned());
    let mut choices = vec![String::new()];
    choices.extend(names);
    Question::choice_starting_at(title, options, choices, current)
}

fn time_signature_steps(app: &App) -> ChoiceStepper {
    let choices = choice_values(app, song::TIME_SIGNATURE.id());
    let mut current = app.session.document.song().get(&song::TIME_SIGNATURE).to_text();
    if !choices.contains(&current) {
        current = TimeSignature::COMMON.to_text();
    }
    ChoiceStepper::from(choices, &current)
}

fn time_signature_question(app: &App) -> Question {
    Question::Text {
        title: messages::MSG_SONG_TIME_SIGNATURE_PROMPT.to_string(),
        value: app.session.document.song().get(&song::TIME_SIGNATURE).to_text(),
    }
}

fn write_typed_time_signature(app: &mut App, text: &str) {
    let text = text.trim().to_string();
    if TimeSignature::from_text(&text).is_ok() {
        SongRef.write(app, song::TIME_SIGNATURE.id(), Some(Data::Text(text)));
        return;
    }
    let words = [
        (fill::TEXT, text.as_str().into()),
        (fill::LOWEST, MIN_BEATS.into()),
        (fill::HIGHEST, MAX_BEATS.into()),
        (fill::UNITS, UNITS_LISTED.into()),
    ];
    app.refuse(&named(errors::ERR_TYPED_NOT_A_TIME_SIGNATURE, &words));
}

fn change_time_signature(app: &mut App, change: &Edit) {
    match change {
        Edit::Choice(chosen) => {
            SongRef.write(app, song::TIME_SIGNATURE.id(), Some(Data::text(chosen)));
        }
        Edit::Text(text) => write_typed_time_signature(app, text),
        _ => {}
    }
}

fn time_signature_field(app: &App, _song: &SongRef) -> Field {
    let shown = app.session.document.song().get(&song::TIME_SIGNATURE).to_text();
    Field::stepped_prompt(song::TIME_SIGNATURE.label(), &shown)
        .on_change(change_time_signature)
        .with_steps(time_signature_steps)
        .with_question(time_signature_question)
}

/// The song's own entry size as a page writes it; None for one step.
fn entry_size(app: &App) -> Option<String> {
    app.session.document.song().own(&song::ENTRY_SIZE).map(|size| size.to_string())
}

fn entry_size_question(app: &App) -> Question {
    let sizes = choice_values(app, song::ENTRY_SIZE.id());
    optional_name_question(
        song::ENTRY_SIZE.label(),
        marks::MSG_ONE_STEP_SHOWN,
        sizes,
        &entry_size(app).unwrap_or_default(),
    )
}

fn entry_size_field(app: &App, _song: &SongRef) -> Field {
    let shown = entry_size(app).unwrap_or_else(|| marks::MSG_ONE_STEP_SHOWN.to_string());
    Field::stepped_picker(song::ENTRY_SIZE.label(), &shown)
        .with_clear(Clearing::Reset)
        .with_stepped_question(entry_size_question)
}

fn scale_steps(app: &App) -> ChoiceStepper {
    let mut choices = vec![String::new()];
    choices.extend(sorted_names(&choice_values(app, song::SCALE.id())));
    let current = app.session.document.song().own(&song::SCALE).unwrap_or_default();
    ChoiceStepper::from(choices, &current)
}

fn scale_question(app: &App) -> Result<Question, &'static str> {
    let names = sorted_names(&choice_values(app, song::SCALE.id()));
    if names.is_empty() {
        return Err(errors::ERR_ADD_A_SCALE_FIRST);
    }
    let current = app.session.document.song().own(&song::SCALE).unwrap_or_default();
    let title = messages::MSG_SONG_SCALE_TITLE;
    Ok(Question::choice_starting_at(title, names.clone(), names, &current))
}

fn scale_field(app: &App, _song: &SongRef) -> Field {
    let scale = app.session.document.song().own(&song::SCALE);
    let shown = scale.unwrap_or_else(|| marks::MSG_NONE_SHOWN.to_string());
    Field::stepped_picker(song::SCALE.label(), &shown)
        .with_clear(Clearing::Clear)
        .with_steps(scale_steps)
        .with_question_unless(scale_question)
}

fn groove_question(app: &App) -> Question {
    let names = sorted_names(&choice_values(app, song::GROOVE.id()));
    let current = app.session.document.song().get(&song::GROOVE);
    let title = messages::MSG_SONG_GROOVE_TITLE;
    Question::choice_starting_at(title, names.clone(), names, &current)
}

fn groove_field(app: &App, _song: &SongRef) -> Field {
    let shown = app.session.document.song().get(&song::GROOVE);
    Field::stepped_picker(song::GROOVE.label(), &shown).with_stepped_question(groove_question)
}

/// The song's genre or its subgenre, which the song stores with the other.
type Style = &'static Setting<TypedTextKind>;

/// Stores a genre or a subgenre; the song keeps the other only where the two belong together.
fn write_style(app: &mut App, style: Style, chosen: Option<Data>) {
    SongRef.write(app, style.id(), chosen);
}

fn change_style(app: &mut App, style: Style, change: &Edit) {
    if let Edit::Choice(chosen) = change {
        write_style(app, style, Some(Data::Text(chosen.clone())));
    }
}

fn style_field(app: &App, style: Style) -> Field {
    let mut offered = vec![marks::MSG_NONE_SHOWN.to_string()];
    offered.extend(choice_values(app, style.id()));
    let value = app.session.document.song().own(style);
    let current = value.unwrap_or_else(|| marks::MSG_NONE_SHOWN.to_string());
    let made = ChoiceField {
        label: style.label(),
        choices: offered,
        current: &current,
        leaves_out: Some(marks::MSG_NONE_SHOWN),
        ..ChoiceField::default()
    };
    Field::choice(made)
        .with_clear(Clearing::Clear)
        .on_change(move |app, change| change_style(app, style, change))
        .on_clear(move |app| write_style(app, style, None))
}

fn genre_field(app: &App, _song: &SongRef) -> Field {
    style_field(app, &song::GENRE)
}

fn subgenre_field(app: &App, _song: &SongRef) -> Field {
    style_field(app, &song::SUBGENRE)
}

fn change_response(app: &mut App, change: &Edit) {
    if let Edit::Choice(chosen) = change {
        let value = Some(Data::Text(chosen.clone()));
        SongRef.write(app, song::LIVE_RESPONSIVENESS.id(), value);
    }
}

fn response_field(app: &App, _song: &SongRef) -> Field {
    let response = app.session.document.song().get(&song::LIVE_RESPONSIVENESS).word();
    let facts = SongRef.row_facts(&app.session.document, song::LIVE_RESPONSIVENESS.id());
    let choices = facts.as_ref().and_then(ResolvedRow::choice_values).unwrap_or_default();
    let names = choices.iter().map(|choice| shown_name(facts.as_ref(), choice)).collect();
    let made = ChoiceField {
        label: song::LIVE_RESPONSIVENESS.label(),
        choices,
        names: Some(names),
        current: response,
        shown: Some(shown_name(facts.as_ref(), response)),
        ..ChoiceField::default()
    };
    Field::choice(made).on_change(change_response)
}

fn preview_question(app: &App) -> Question {
    let names = sorted_names(&choice_values(app, song::PREVIEW_INSTRUMENT.id()));
    let current = app.session.document.song().own(&song::PREVIEW_INSTRUMENT);
    optional_name_question(
        messages::MSG_PREVIEW_INSTRUMENT_TITLE,
        labels::MSG_PREVIEW_INSTRUMENT_UNSET,
        names,
        &current.unwrap_or_default(),
    )
}

fn preview_field(app: &App, _song: &SongRef) -> Field {
    let value = app.session.document.song().own(&song::PREVIEW_INSTRUMENT);
    let shown = value.unwrap_or_else(|| labels::MSG_PREVIEW_INSTRUMENT_UNSET.to_string());
    Field::stepped_picker(song::PREVIEW_INSTRUMENT.label(), &shown)
        .with_clear(Clearing::Clear)
        .with_stepped_question(preview_question)
}

fn change_visualizer(app: &mut App, change: &Edit) {
    let Edit::Choice(chosen) = change else {
        return;
    };
    let value = Some(Data::Text(chosen.clone()));
    SongRef.write(app, song::VISUALIZER.id(), value);
}

fn clear_visualizer(app: &mut App) {
    SongRef.write(app, song::VISUALIZER.id(), None);
}

fn visualizer_field(app: &App, _song: &SongRef) -> Field {
    let visualizer =
        app.session.document.song().own(&song::VISUALIZER).map(|visualizer| visualizer.word());
    let first = labels::MSG_SETS_VISUALIZER_CHOICE;
    let mut choices = vec![first.to_string()];
    let mut names = vec![first.to_string()];
    for name in choice_values(app, song::VISUALIZER.id()) {
        names.push(mode_name(&name));
        choices.push(name);
    }
    let made = ChoiceField {
        label: song::VISUALIZER.label(),
        choices,
        names: Some(names),
        current: visualizer.unwrap_or(first),
        shown: Some(visualizer.map_or(first.to_string(), mode_name)),
        leaves_out: Some(first),
        ..ChoiceField::default()
    };
    Field::choice(made).on_change(change_visualizer).on_clear(clear_visualizer)
}

/// The values a setting of the song is chosen from, in its row's order.
fn choice_values(app: &App, setting: SettingId) -> Vec<String> {
    let facts = SongRef.row_facts(&app.session.document, setting);
    facts.as_ref().and_then(ResolvedRow::choice_values).unwrap_or_default()
}

/// The name a value shows by among a row's choices, the value itself where no choice has it.
fn shown_name(facts: Option<&ResolvedRow>, value: &str) -> String {
    facts.and_then(|facts| facts.value_label(value)).unwrap_or_else(|| value.to_string())
}
