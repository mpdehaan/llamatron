// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Specs for the settings of the current song.

use llamatron_model::file::data::Data;
use llamatron_model::objects::song::rows::SongSurroundings;
use llamatron_model::objects::song::{Song, SongField};
use llamatron_model::schema::tables::defaults;
use llamatron_model::values::tables::time_signature::{MAX_BEATS, MIN_BEATS, UNITS_LISTED};
use llamatron_model::values::time_signature::TimeSignature;
use llamatron_names::{characters, fill};
use llamatron_strings::{errors, labels, marks, messages, named};

use crate::document::settings::{exact_text, mode_name, sorted_names};
use crate::fields::field::{ChoiceField, Edit, Field, NumberField, Steps};
use crate::fields::question::Question;
use crate::fields::row_facts::RowFacts;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{CurrentSong, SettingsTarget};
use crate::page_core::app::App;

pub static SETTINGS: &[SettingSpec<CurrentSong>] = &[
    SettingSpec {
        build_with: Some(tempo_field),
        ..SettingSpec::hints(SongField::Tempo)
    },
    SettingSpec {
        build_with: Some(time_signature_field),
        ..SettingSpec::hints(SongField::TimeSignature)
    },
    SettingSpec {
        build_with: Some(entry_size_field),
        ..SettingSpec::hints(SongField::EntrySize)
    },
    SettingSpec {
        build_with: Some(scale_field),
        ..SettingSpec::hints(SongField::Scale)
    },
    SettingSpec {
        build_with: Some(groove_field),
        ..SettingSpec::hints(SongField::Groove)
    },
    SettingSpec {
        build_with: Some(genre_field),
        ..SettingSpec::hints(SongField::Genre)
    },
    SettingSpec {
        build_with: Some(subgenre_field),
        ..SettingSpec::hints(SongField::Subgenre)
    },
    SettingSpec {
        build_with: Some(response_field),
        ..SettingSpec::hints(SongField::LiveResponsiveness)
    },
    SettingSpec {
        build_with: Some(preview_field),
        ..SettingSpec::hints(SongField::PreviewInstrument)
    },
    SettingSpec {
        build_with: Some(visualizer_field),
        ..SettingSpec::hints(SongField::Visualizer)
    },
];

fn optional_name_question(title: &str, none: &str, names: Vec<String>, current: &str) -> Question {
    let mut options = vec![none.to_string()];
    options.extend(names.iter().cloned());
    let mut choices = vec![String::new()];
    choices.extend(names);
    Question::choice_starting_at(title, options, choices, current)
}

fn tempo_field(app: &App, _song: &CurrentSong) -> Field {
    let facts = facts_of(app, SongField::Tempo);
    let tempo = exact_text(app.document.song().tempo());
    let whole = tempo.split(characters::DECIMAL_POINT).next();
    let words = [(fill::TEMPO, tempo.as_str().into())];
    let made = NumberField {
        label: facts.label,
        number: whole.and_then(|whole| whole.parse().ok()),
        lowest: facts.range.map(|(lowest, _)| lowest),
        highest: facts.range.map(|(_, highest)| highest),
        shown: Some(named(marks::MSG_TEMPO_SHOWN, &words)),
        ..NumberField::default()
    };
    Field::number(made)
}

fn time_signature_steps(app: &App) -> Steps {
    let choices = choice_values(app, SongField::TimeSignature);
    let mut current = app.document.song().time_signature().to_text();
    if !choices.contains(&current) {
        current = defaults::DEFAULT_TIME_SIGNATURE.to_string();
    }
    Steps::from(choices, &current)
}

fn time_signature_question(app: &App) -> Question {
    Question::Text {
        title: messages::MSG_SONG_TIME_SIGNATURE_PROMPT.to_string(),
        value: app.document.song().time_signature().to_text(),
    }
}

fn write_typed_time_signature(app: &mut App, text: &str) {
    let text = text.trim().to_string();
    if TimeSignature::from_text(&text).is_ok() {
        CurrentSong.write(app, SongField::TimeSignature, Some(Data::Text(text)));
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
            CurrentSong.write(app, SongField::TimeSignature, Some(Data::text(chosen)));
        }
        Edit::Text(text) => write_typed_time_signature(app, text),
        _ => {}
    }
}

fn time_signature_field(app: &App, _song: &CurrentSong) -> Field {
    let shown = app.document.song().time_signature().to_text();
    let label = facts_of(app, SongField::TimeSignature).label;
    Field::stepped_prompt(label, &shown)
        .on_change(change_time_signature)
        .with_steps(time_signature_steps)
        .with_question(time_signature_question)
}

fn entry_size_question(app: &App) -> Question {
    let sizes = choice_values(app, SongField::EntrySize);
    let current = app.document.song().entry_size();
    optional_name_question(
        facts_of(app, SongField::EntrySize).label,
        marks::MSG_ONE_STEP_SHOWN,
        sizes,
        &current.unwrap_or_default(),
    )
}

fn entry_size_field(app: &App, _song: &CurrentSong) -> Field {
    let value = app.document.song().entry_size();
    let shown = value.unwrap_or_else(|| marks::MSG_ONE_STEP_SHOWN.to_string());
    Field::stepped_picker(facts_of(app, SongField::EntrySize).label, &shown)
        .with_clear(marks::MSG_ONE_STEP_SHOWN)
        .with_stepped_question(entry_size_question)
}

fn scale_steps(app: &App) -> Steps {
    let mut choices = vec![String::new()];
    choices.extend(sorted_names(&choice_values(app, SongField::Scale)));
    let current = app.document.song().scale_name().unwrap_or_default();
    Steps::from(choices, &current)
}

fn scale_question(app: &App) -> Result<Question, &'static str> {
    let names = sorted_names(&choice_values(app, SongField::Scale));
    if names.is_empty() {
        return Err(errors::ERR_ADD_A_SCALE_FIRST);
    }
    let current = app.document.song().scale_name().unwrap_or_default();
    let title = messages::MSG_SONG_SCALE_TITLE;
    Ok(Question::choice_starting_at(
        title,
        names.clone(),
        names,
        &current,
    ))
}

fn scale_field(app: &App, _song: &CurrentSong) -> Field {
    let scale = app.document.song().scale_name();
    let shown = scale.unwrap_or_else(|| marks::MSG_NONE_SHOWN.to_string());
    Field::stepped_picker(facts_of(app, SongField::Scale).label, &shown)
        .with_clear(marks::MSG_NONE_SHOWN)
        .with_steps(scale_steps)
        .with_question_unless(scale_question)
}

fn groove_question(app: &App) -> Question {
    let names = sorted_names(&choice_values(app, SongField::Groove));
    let current = app.document.song().groove();
    let title = messages::MSG_SONG_GROOVE_TITLE;
    Question::choice_starting_at(title, names.clone(), names, &current)
}

fn groove_field(app: &App, _song: &CurrentSong) -> Field {
    let shown = app.document.song().groove();
    let label = facts_of(app, SongField::Groove).label;
    Field::stepped_picker(label, &shown).with_stepped_question(groove_question)
}

#[derive(Clone, Copy)]
enum Style {
    Genre,
    Subgenre,
}

impl Style {
    fn field(self) -> SongField {
        match self {
            Style::Genre => SongField::Genre,
            Style::Subgenre => SongField::Subgenre,
        }
    }

    fn value(self, song: &Song) -> Option<String> {
        match self {
            Style::Genre => song.genre(),
            Style::Subgenre => song.subgenre(),
        }
    }
}

/// Stores a genre or a subgenre; the song keeps the other only where the two belong together.
fn write_style(app: &mut App, style: Style, chosen: Option<Data>) {
    CurrentSong.write(app, style.field(), chosen);
}

fn change_style(app: &mut App, style: Style, change: &Edit) {
    if let Edit::Choice(chosen) = change {
        write_style(app, style, Some(Data::Text(chosen.clone())));
    }
}

fn style_field(app: &App, style: Style) -> Field {
    let song = app.document.song();
    let mut offered = vec![marks::MSG_NONE_SHOWN.to_string()];
    offered.extend(choice_values(app, style.field()));
    let value = style.value(song);
    let current = value.unwrap_or_else(|| marks::MSG_NONE_SHOWN.to_string());
    let made = ChoiceField {
        label: facts_of(app, style.field()).label,
        choices: offered,
        current: &current,
        leaves_out: Some(marks::MSG_NONE_SHOWN),
        ..ChoiceField::default()
    };
    Field::choice(made)
        .with_clear(marks::MSG_NONE_SHOWN)
        .on_change(move |app, change| change_style(app, style, change))
        .on_clear(move |app| write_style(app, style, None))
}

fn genre_field(app: &App, _song: &CurrentSong) -> Field {
    style_field(app, Style::Genre)
}

fn subgenre_field(app: &App, _song: &CurrentSong) -> Field {
    style_field(app, Style::Subgenre)
}

fn change_response(app: &mut App, change: &Edit) {
    if let Edit::Choice(chosen) = change {
        let value = Some(Data::Text(chosen.clone()));
        CurrentSong.write(app, SongField::LiveResponsiveness, value);
    }
}

fn response_field(app: &App, _song: &CurrentSong) -> Field {
    let response = app.document.song().live_responsiveness();
    let facts = facts_of(app, SongField::LiveResponsiveness);
    let choices = facts.choice_values().unwrap_or_default();
    let names: Vec<String> = choices
        .iter()
        .map(|choice| shown_name(&facts, choice))
        .collect();
    let made = ChoiceField {
        label: facts.label,
        choices,
        names: Some(names),
        current: &response,
        shown: Some(shown_name(&facts, &response)),
        ..ChoiceField::default()
    };
    Field::choice(made).on_change(change_response)
}

fn preview_question(app: &App) -> Question {
    let names = sorted_names(&choice_values(app, SongField::PreviewInstrument));
    let current = app.document.song().preview_instrument();
    optional_name_question(
        messages::MSG_PREVIEW_INSTRUMENT_TITLE,
        labels::MSG_PREVIEW_INSTRUMENT_UNSET,
        names,
        &current.unwrap_or_default(),
    )
}

fn preview_field(app: &App, _song: &CurrentSong) -> Field {
    let value = app.document.song().preview_instrument();
    let shown = value.unwrap_or_else(|| labels::MSG_PREVIEW_INSTRUMENT_UNSET.to_string());
    Field::stepped_picker(facts_of(app, SongField::PreviewInstrument).label, &shown)
        .with_clear(labels::MSG_PREVIEW_INSTRUMENT_UNSET)
        .with_stepped_question(preview_question)
}

fn change_visualizer(app: &mut App, change: &Edit) {
    let Edit::Choice(chosen) = change else {
        return;
    };
    let value = Some(Data::Text(chosen.clone()));
    CurrentSong.write(app, SongField::Visualizer, value);
}

fn clear_visualizer(app: &mut App) {
    CurrentSong.write(app, SongField::Visualizer, None);
}

fn visualizer_field(app: &App, _song: &CurrentSong) -> Field {
    let visualizer = app.document.song().visualizer();
    let facts = facts_of(app, SongField::Visualizer);
    let first = labels::MSG_SETS_VISUALIZER_CHOICE;
    let mut choices = vec![first.to_string()];
    let mut names = vec![first.to_string()];
    for name in facts.choice_values().unwrap_or_default() {
        names.push(mode_name(&name));
        choices.push(name);
    }
    let made = ChoiceField {
        label: facts.label,
        choices,
        names: Some(names),
        current: visualizer.as_deref().unwrap_or(first),
        shown: Some(visualizer.as_deref().map_or(first.to_string(), mode_name)),
        leaves_out: Some(first),
        ..ChoiceField::default()
    };
    Field::choice(made)
        .on_change(change_visualizer)
        .on_clear(clear_visualizer)
}

/// What the song's own row says of a field where the song stands.
fn facts_of(app: &App, field: SongField) -> RowFacts {
    let song = app.document.song();
    let around = SongSurroundings {
        set: app.document.setlist(),
    };
    RowFacts::of(&field.row(), song, &around, &song.with_settings_only())
}

/// The values a field of the song is chosen from, in the row's order.
fn choice_values(app: &App, field: SongField) -> Vec<String> {
    facts_of(app, field).choice_values().unwrap_or_default()
}

/// The name a value shows by among a row's choices, the value itself where no choice has it.
fn shown_name(facts: &RowFacts, value: &str) -> String {
    facts.shown_name(value).unwrap_or_else(|| value.to_string())
}
