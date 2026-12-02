// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the current song's settings are shown: its tempo, time signature, entry size, scale, groove, its genre,
//! subgenre and variant, how soon an edit is heard, the instrument a pattern is heard through, and its visualizer.

use llamatron_model::file::data::Data;
use llamatron_model::objects::song::{sensible_visualizer, Song};
use llamatron_model::schema::tables::defaults;
use llamatron_model::schema::tables::file_format::{
    Section, SongSetting, LIVE_RESPONSIVENESSES, STEP_SIZE_CHOICES, TIME_SIGNATURE_CHOICES,
    VISUALIZER_NAMES,
};
use llamatron_model::schema::tables::genres::{GENRES, SUBGENRES, VARIANTS};
use llamatron_model::schema::tables::limits::{MAX_TEMPO, MIN_TEMPO};
use llamatron_model::values::tables::time_signature::{MAX_BEATS, MIN_BEATS, UNITS_LISTED};
use llamatron_model::values::time_signature::TimeSignature;
use llamatron_names::{characters, fill};
use llamatron_strings::{errors, labels, legends, marks, messages, named};

use crate::document::settings::{mode_name, named_in, number_text, song_text, sorted_names};
use crate::fields::field::{ChoiceField, Edit, Field, NumberField, Steps};
use crate::fields::owner::{CurrentSong, Owner};
use crate::fields::pickers::groove_names;
use crate::fields::question::Question;
use crate::fields::setting_spec::SettingSpec;
use crate::page_core::app::App;

pub static SETTINGS: &[SettingSpec<CurrentSong>] = &[
    SettingSpec {
        build_with: Some(tempo_field),
        ..SettingSpec::of(SongSetting::TEMPO, labels::MSG_TEMPO_LABEL)
    },
    SettingSpec {
        build_with: Some(time_signature_field),
        ..SettingSpec::of(
            SongSetting::TIME_SIGNATURE,
            labels::MSG_TIME_SIGNATURE_LABEL,
        )
    },
    SettingSpec {
        build_with: Some(entry_size_field),
        ..SettingSpec::of(SongSetting::ENTRY_SIZE, labels::MSG_ENTRY_SIZE_LABEL)
    },
    SettingSpec {
        build_with: Some(scale_field),
        ..SettingSpec::of(SongSetting::SCALE, labels::MSG_SCALE_LABEL)
    },
    SettingSpec {
        build_with: Some(groove_field),
        ..SettingSpec::of(SongSetting::GROOVE, labels::MSG_GROOVE_LABEL)
    },
    SettingSpec {
        build_with: Some(genre_field),
        ..SettingSpec::of(SongSetting::GENRE, labels::MSG_GENRE_LABEL)
    },
    SettingSpec {
        build_with: Some(subgenre_field),
        ..SettingSpec::of(SongSetting::SUBGENRE, labels::MSG_SUBGENRE_LABEL)
    },
    SettingSpec {
        build_with: Some(variant_field),
        ..SettingSpec::of(SongSetting::VARIANT, labels::MSG_VARIANT_LABEL)
    },
    SettingSpec {
        build_with: Some(response_field),
        ..SettingSpec::of(
            SongSetting::LIVE_RESPONSIVENESS,
            labels::MSG_LIVE_RESPONSIVENESS_LABEL,
        )
    },
    SettingSpec {
        build_with: Some(preview_field),
        ..SettingSpec::of(
            SongSetting::PREVIEW_INSTRUMENT,
            labels::MSG_PREVIEW_INSTRUMENT_LABEL,
        )
    },
    SettingSpec {
        build_with: Some(visualizer_field),
        ..SettingSpec::of(SongSetting::VISUALIZER, labels::MSG_VISUALIZER_LABEL)
    },
];

/// The names of a section's items, sorted as a picker lists them.
fn item_names(app: &App, section: &str) -> Vec<String> {
    let items = app.document.get_setlist().items(section);
    let names: Vec<String> = items.iter().map(|(name, _)| name.clone()).collect();
    sorted_names(&names)
}

/// A picker of names after a first row that leaves the setting out, opening on the current name.
fn names_after_none_question(
    title: &str,
    none: &str,
    names: Vec<String>,
    current: &str,
) -> Question {
    let mut options = vec![none.to_string()];
    options.extend(names.iter().cloned());
    let mut choices = vec![String::new()];
    choices.extend(names);
    Question::choice_starting_at(title, options, choices, current)
}

/// The song's Tempo, in beats a minute.
fn tempo_field(app: &App, _song: &CurrentSong) -> Field {
    let tempo = number_text(&app.document.song().get_tempo());
    let whole = tempo.split(characters::DECIMAL_POINT).next();
    let words = [(fill::TEMPO, tempo.as_str().into())];
    let made = NumberField {
        label: labels::MSG_TEMPO_LABEL,
        number: whole.and_then(|whole| whole.parse().ok()),
        lowest: Some(MIN_TEMPO),
        highest: Some(MAX_TEMPO),
        shown: Some(named(marks::MSG_TEMPO_SHOWN, &words)),
        ..NumberField::default()
    };
    Field::number(made)
}

/// The time signatures `[` and `]` step through, from the song's, or from the default where the song's is none of them.
fn time_signature_steps(app: &App) -> Steps {
    let mut choices = Vec::new();
    for choice in TIME_SIGNATURE_CHOICES {
        choices.push(choice.to_string());
    }
    let mut current = app.document.song().get_time_signature().to_text();
    if !choices.contains(&current) {
        current = defaults::DEFAULT_TIME_SIGNATURE.to_string();
    }
    Steps::from(choices, &current)
}

/// ENTER on the Time Signature: the song's typed anew.
fn time_signature_question(app: &App) -> Question {
    Question::Text {
        title: messages::MSG_SONG_TIME_SIGNATURE_PROMPT.to_string(),
        value: app.document.song().get_time_signature().to_text(),
    }
}

/// A typed time signature written, or refused with what it must be where it is none.
fn write_typed_time_signature(app: &mut App, text: &str) {
    let text = text.trim().to_string();
    if TimeSignature::from_text(&text).is_ok() {
        CurrentSong.write(app, SongSetting::TIME_SIGNATURE, Some(Data::Text(text)));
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

/// The Time Signature stepped along the usual ones, or typed.
fn change_time_signature(app: &mut App, change: &Edit) {
    match change {
        Edit::Choice(chosen) => {
            CurrentSong.write(app, SongSetting::TIME_SIGNATURE, Some(Data::text(chosen)));
        }
        Edit::Text(text) => write_typed_time_signature(app, text),
        _ => {}
    }
}

/// The song's Time Signature, stepped along the usual ones and typed with ENTER.
fn time_signature_field(app: &App, _song: &CurrentSong) -> Field {
    let shown = app.document.song().get_time_signature().to_text();
    Field::custom(labels::MSG_TIME_SIGNATURE_LABEL, &shown)
        .with_adjust()
        .with_enter(legends::What::EDIT)
        .on_change(change_time_signature)
        .with_steps(time_signature_steps)
        .with_question(time_signature_question)
}

/// ENTER on the Entry Size: a picker of the sizes, one step first.
fn entry_size_question(app: &App) -> Question {
    let mut sizes = Vec::new();
    for choice in STEP_SIZE_CHOICES {
        sizes.push(choice.to_string());
    }
    let current = song_text(app.document.song(), SongSetting::ENTRY_SIZE);
    names_after_none_question(
        labels::MSG_ENTRY_SIZE_LABEL,
        marks::MSG_ONE_STEP_SHOWN,
        sizes,
        &current.unwrap_or_default(),
    )
}

/// The song's Entry Size: one of the step sizes, or one step where it has none, which Bksp gives back.
fn entry_size_field(app: &App, _song: &CurrentSong) -> Field {
    let written = song_text(app.document.song(), SongSetting::ENTRY_SIZE);
    let shown = written.unwrap_or_else(|| marks::MSG_ONE_STEP_SHOWN.to_string());
    Field::custom(labels::MSG_ENTRY_SIZE_LABEL, &shown)
        .with_adjust()
        .with_picker()
        .with_clear(marks::MSG_ONE_STEP_SHOWN)
        .with_stepped_question(entry_size_question)
}

/// The scales `[` and `]` step through: none, the empty choice, then the set's scales.
fn scale_steps(app: &App) -> Steps {
    let mut choices = vec![String::new()];
    choices.extend(item_names(app, Section::SCALES));
    let current = app.document.song().get_scale_name().unwrap_or_default();
    Steps::from(choices, &current)
}

/// ENTER on the Scale: a picker of the set's scales, refused where the set has none.
fn scale_question(app: &App) -> Result<Question, &'static str> {
    let names = item_names(app, Section::SCALES);
    if names.is_empty() {
        return Err(errors::ERR_ADD_A_SCALE_FIRST);
    }
    let current = app.document.song().get_scale_name().unwrap_or_default();
    let title = messages::MSG_SONG_SCALE_TITLE;
    Ok(Question::choice_starting_at(
        title,
        names.clone(),
        names,
        &current,
    ))
}

/// The song's Scale: one of the set's, or none, which Bksp gives back.
fn scale_field(app: &App, _song: &CurrentSong) -> Field {
    let scale = app.document.song().get_scale_name();
    let shown = scale.unwrap_or_else(|| marks::MSG_NONE_SHOWN.to_string());
    Field::custom(labels::MSG_SCALE_LABEL, &shown)
        .with_adjust()
        .with_picker()
        .with_clear(marks::MSG_NONE_SHOWN)
        .with_steps(scale_steps)
        .with_question_unless(scale_question)
}

/// The song's groove, the default where it names none.
fn current_groove(song: &Song) -> String {
    let written = song_text(song, SongSetting::GROOVE);
    written.unwrap_or_else(|| defaults::DEFAULT_GROOVE.to_string())
}

/// ENTER on the Groove: a picker of the grooves.
fn groove_question(app: &App) -> Question {
    let names = sorted_names(&groove_names(app));
    let current = current_groove(app.document.song());
    let title = messages::MSG_SONG_GROOVE_TITLE;
    Question::choice_starting_at(title, names.clone(), names, &current)
}

/// The song's Groove, one of the grooves, chosen in a picker that `[` and `]` step through.
fn groove_field(app: &App, _song: &CurrentSong) -> Field {
    let shown = current_groove(app.document.song());
    Field::custom(labels::MSG_GROOVE_LABEL, &shown)
        .with_adjust()
        .with_picker()
        .with_stepped_question(groove_question)
}

/// Which of the song's style settings a field holds.
#[derive(Clone, Copy)]
enum Style {
    Genre,
    Subgenre,
    Variant,
}

impl Style {
    fn setting(self) -> &'static str {
        match self {
            Style::Genre => SongSetting::GENRE,
            Style::Subgenre => SongSetting::SUBGENRE,
            Style::Variant => SongSetting::VARIANT,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Style::Genre => labels::MSG_GENRE_LABEL,
            Style::Subgenre => labels::MSG_SUBGENRE_LABEL,
            Style::Variant => labels::MSG_VARIANT_LABEL,
        }
    }

    /// The choices a song offers for the style: every genre, the subgenres of its genre, or the variants of its
    /// subgenre, none for a style not chosen.
    fn choices(self, song: &Song) -> &'static [&'static str] {
        let genre = song_text(song, SongSetting::GENRE);
        let subgenre = song_text(song, SongSetting::SUBGENRE);
        match self {
            Style::Genre => GENRES,
            Style::Subgenre => subgenres_of(genre.as_deref()),
            Style::Variant => variants_of(genre.as_deref(), subgenre.as_deref()),
        }
    }
}

/// The subgenres a genre offers, none for no genre.
fn subgenres_of(genre: Option<&str>) -> &'static [&'static str] {
    let found = SUBGENRES.iter().find(|(found, _)| Some(*found) == genre);
    found.map_or(&[], |(_, subgenres)| subgenres)
}

/// The variants a subgenre of a genre offers, none for a style not chosen.
fn variants_of(genre: Option<&str>, subgenre: Option<&str>) -> &'static [&'static str] {
    let of_genre = VARIANTS.iter().find(|(found, _)| Some(*found) == genre);
    let Some((_, by_subgenre)) = of_genre else {
        return &[];
    };
    let found = by_subgenre
        .iter()
        .find(|(found, _)| Some(*found) == subgenre);
    found.map_or(&[], |(_, variants)| variants)
}

/// Write the song's genre, subgenre or variant, the other two as they are, each kept only where it fits the ones
/// before it.
fn write_style(app: &mut App, style: Style, chosen: Option<Data>) {
    let song = app.document.song();
    let written = |name: &str| song_text(song, name).map(Data::Text);
    let mut genre = written(SongSetting::GENRE);
    let mut subgenre = written(SongSetting::SUBGENRE);
    let mut variant = written(SongSetting::VARIANT);
    match style {
        Style::Genre => genre = chosen,
        Style::Subgenre => subgenre = chosen,
        Style::Variant => variant = chosen,
    }
    let name = app.document.get_current_song_name().to_string();
    app.document.change_set(|setlist| {
        if let Some(song) = setlist.get_song_mut(&name) {
            song.set_style(genre.as_ref(), subgenre.as_ref(), variant.as_ref());
        }
    });
}

/// The genre, subgenre or variant chosen.
fn change_style(app: &mut App, style: Style, change: &Edit) {
    if let Edit::Choice(chosen) = change {
        write_style(app, style, Some(Data::Text(chosen.clone())));
    }
}

/// A field for the song's genre, subgenre or variant: one of the choices, or (none).
fn style_field(app: &App, style: Style) -> Field {
    let song = app.document.song();
    let mut offered = vec![marks::MSG_NONE_SHOWN.to_string()];
    for choice in style.choices(song) {
        offered.push(choice.to_string());
    }
    let written = song_text(song, style.setting());
    let current = written.unwrap_or_else(|| marks::MSG_NONE_SHOWN.to_string());
    let made = ChoiceField {
        label: style.label(),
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

fn variant_field(app: &App, _song: &CurrentSong) -> Field {
    style_field(app, Style::Variant)
}

/// How soon an edit is heard, chosen, and written whichever it is.
fn change_response(app: &mut App, change: &Edit) {
    if let Edit::Choice(chosen) = change {
        let value = Some(Data::Text(chosen.clone()));
        CurrentSong.write(app, SongSetting::LIVE_RESPONSIVENESS, value);
    }
}

/// How soon an edit is heard while the song plays, each choice shown by its name.
fn response_field(app: &App, _song: &CurrentSong) -> Field {
    let written = song_text(app.document.song(), SongSetting::LIVE_RESPONSIVENESS);
    let response = written.unwrap_or_else(|| defaults::DEFAULT_LIVE_RESPONSIVENESS.to_string());
    let mut choices = Vec::new();
    let mut names = Vec::new();
    for choice in LIVE_RESPONSIVENESSES {
        choices.push(choice.to_string());
        names.push(named_in(labels::MSG_LIVE_RESPONSIVENESS_NAMES, choice));
    }
    let made = ChoiceField {
        label: labels::MSG_LIVE_RESPONSIVENESS_LABEL,
        choices,
        current: &response,
        shown: Some(named_in(labels::MSG_LIVE_RESPONSIVENESS_NAMES, &response)),
        ..ChoiceField::default()
    };
    Field::choice(made)
        .with_choice_labels(names)
        .on_change(change_response)
}

/// ENTER on the Preview Instrument: a picker of the set's instruments, none first.
fn preview_question(app: &App) -> Question {
    let names = item_names(app, Section::INSTRUMENTS);
    let current = song_text(app.document.song(), SongSetting::PREVIEW_INSTRUMENT);
    names_after_none_question(
        messages::MSG_PREVIEW_INSTRUMENT_TITLE,
        labels::MSG_PREVIEW_INSTRUMENT_UNSET,
        names,
        &current.unwrap_or_default(),
    )
}

/// The instrument a pattern is heard through: one of the set's, or unset, which Bksp gives back.
fn preview_field(app: &App, _song: &CurrentSong) -> Field {
    let written = song_text(app.document.song(), SongSetting::PREVIEW_INSTRUMENT);
    let shown = written.unwrap_or_else(|| labels::MSG_PREVIEW_INSTRUMENT_UNSET.to_string());
    Field::custom(labels::MSG_PREVIEW_INSTRUMENT_LABEL, &shown)
        .with_adjust()
        .with_picker()
        .with_clear(labels::MSG_PREVIEW_INSTRUMENT_UNSET)
        .with_stepped_question(preview_question)
}

/// The Visualizer chosen.
fn change_visualizer(app: &mut App, change: &Edit) {
    let Edit::Choice(chosen) = change else {
        return;
    };
    let value = Some(Data::Text(chosen.clone()));
    CurrentSong.write(app, SongSetting::VISUALIZER, sensible_visualizer(value));
}

/// The set's choice chosen, which leaves the song's own Visualizer out.
fn take_sets_visualizer(app: &mut App) {
    CurrentSong.write(app, SongSetting::VISUALIZER, sensible_visualizer(None));
}

/// The song's visualizer, the set's first, each mode shown by its name.
fn visualizer_field(app: &App, _song: &CurrentSong) -> Field {
    let visualizer = song_text(app.document.song(), SongSetting::VISUALIZER);
    let first = labels::MSG_SETS_VISUALIZER_CHOICE;
    let mut choices = vec![first.to_string()];
    let mut names = vec![first.to_string()];
    for name in VISUALIZER_NAMES {
        choices.push(name.to_string());
        names.push(mode_name(name));
    }
    let made = ChoiceField {
        label: labels::MSG_VISUALIZER_LABEL,
        choices,
        current: visualizer.as_deref().unwrap_or(first),
        shown: Some(visualizer.as_deref().map_or(first.to_string(), mode_name)),
        leaves_out: Some(first),
    };
    Field::choice(made)
        .with_choice_labels(names)
        .on_change(change_visualizer)
        .on_clear(take_sets_visualizer)
}
