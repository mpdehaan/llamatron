// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Specs for the settings of a scene.

use llamatron_engine::units::{percent_of, DEFAULT_TEMPO};
use llamatron_math::rational::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::song::{Scene, Song};
use llamatron_model::schema::tables::defaults::DEFAULT_REPEAT;
use llamatron_model::schema::tables::limits::{MAX_TEMPO_PERCENT, MIN_TEMPO_PERCENT};
use llamatron_model::schema::tables::settings::Plain;
use llamatron_model::schema::validation::number;
use llamatron_names::file_format::{SceneSetting, Section, SongSetting};
use llamatron_names::{file_format, fill};
use llamatron_strings::fill::shortest_float;
use llamatron_strings::{labels, legends, marks, messages, named, names, shown};

use crate::fields::field::{Edit, Field, NumberField};
use crate::fields::pickers::{groove_answer, groove_question, AS_WRITTEN};
use crate::fields::question::Question;
use crate::fields::setting_spec::{Inherited, ResetOption, SettingSpec};
use crate::fields::settings_target::{SceneRef, SettingsTarget};
use crate::page_core::app::App;
use crate::widgets::controls::from_above::{Above, FromAbove};

pub static SETTINGS: &[SettingSpec<SceneRef>] = &[
    SettingSpec {
        title: Some(messages::MSG_RENAME_SCENE_PROMPT),
        taken_names: Some(other_scene_names),
        prompt_initial: Some(scene_name),
        ..SettingSpec::new(SceneSetting::NAME, labels::MSG_NAME_LABEL)
    },
    SettingSpec {
        none_label: Some(marks::MSG_NONE_SHOWN),
        ..SettingSpec::new(SceneSetting::SECTION, labels::MSG_SCENE_SECTION_LABEL)
    },
    SettingSpec {
        omitted_default: Some(Plain::Whole(DEFAULT_REPEAT)),
        ..SettingSpec::new(SceneSetting::REPEAT, labels::MSG_REPEAT_LABEL)
    },
    SettingSpec {
        omitted_default: Some(Plain::Flag(true)),
        ..SettingSpec::new(
            SceneSetting::LAUNCH_TOGETHER,
            labels::MSG_LAUNCH_TOGETHER_LABEL,
        )
    },
    SettingSpec {
        title: Some(messages::MSG_SCENE_SCALE_TITLE),
        inherited: Some(Inherited {
            source: Above::Song,
            value: song_scale,
        }),
        reset: Some(ResetOption {
            legend: legends::MSG_FROM_SONG_WHAT,
            option: labels::MSG_SONG_OPTION,
            description: "",
        }),
        choices: Some(scales),
        ..SettingSpec::new(SceneSetting::SCALE, labels::MSG_SCALE_LABEL)
    },
    SettingSpec {
        build_with: Some(groove_field),
        ..SettingSpec::new(SceneSetting::GROOVE, labels::MSG_GROOVE_LABEL)
    },
    SettingSpec {
        build_with: Some(tempo_field),
        ..SettingSpec::new(SceneSetting::TEMPO, labels::MSG_TEMPO_LABEL)
    },
];

pub(crate) fn scene_name(app: &App, scene: &SceneRef) -> String {
    let own = scene.scene_in(app.document.song()).and_then(Scene::name);
    own.unwrap_or_else(|| {
        let number = scene.index + 1;
        named(names::MSG_NEW_SCENE_NAME, &[(fill::NUMBER, number.into())])
    })
}

fn other_scene_names(app: &App, scene: &SceneRef) -> Vec<String> {
    let mut names = Vec::new();
    for (index, other) in app.document.song().scenes().iter().enumerate() {
        if index != scene.index {
            names.extend(other.name());
        }
    }
    names
}

fn song_scale(app: &App, _scene: &SceneRef) -> String {
    let scale = app.document.song().scale_name();
    scale.unwrap_or_else(|| messages::MSG_NO_SCALE.to_string())
}

fn scales(app: &App, _scene: &SceneRef) -> Vec<String> {
    let scales = app.document.setlist().items(Section::SCALES);
    scales.iter().map(|(name, _)| name.clone()).collect()
}

fn groove_text(song: &Song, scene: &Scene) -> String {
    match scene.stored_value(SceneSetting::GROOVE) {
        None | Some(Data::Null) => {
            let value = song.stored_value(SongSetting::GROOVE);
            let song_groove = value.and_then(Data::as_str);
            let from_song = FromAbove {
                value: song_groove.unwrap_or(file_format::MatrixSource::NONE),
                above: Above::Song,
            };
            from_song.shown()
        }
        Some(Data::Bool(false)) => marks::MSG_GROOVE_OFF_SHOWN.to_string(),
        Some(value) => value.as_str().unwrap_or("").to_string(),
    }
}

fn scene_groove_question(app: &App, scene: &SceneRef) -> Question {
    let current = scene.stored_value(&app.document, SceneSetting::GROOVE);
    groove_question(
        app,
        messages::MSG_SCENE_GROOVE_TITLE,
        labels::MSG_SONG_OPTION,
        current,
    )
}

fn change_groove(app: &mut App, scene: &SceneRef, change: &Edit) {
    if let Edit::Choice(chosen) = change {
        scene.write(app, SceneSetting::GROOVE, groove_answer(chosen));
    }
}

fn groove_field(app: &App, scene: &SceneRef) -> Field {
    let song = app.document.song();
    let held = scene.scene_in(song);
    let shown = held.map(|held| groove_text(song, held));
    let scene = *scene;
    Field::stepped_picker(labels::MSG_GROOVE_LABEL, &shown.unwrap_or_default())
        .with_clear(legends::MSG_FROM_SONG_WHAT)
        .with_stepped_question(move |app| scene_groove_question(app, &scene))
        .on_change(move |app, change| change_groove(app, &scene, change))
        .on_clear(move |app| scene.write(app, SceneSetting::GROOVE, None))
}

pub(crate) fn tempo_text(tempo: Rational) -> String {
    if tempo.denominator() == 1 {
        tempo.numerator().to_string()
    } else {
        shortest_float(tempo.to_float())
    }
}

pub(crate) fn rational(value: Option<&Data>) -> Option<Rational> {
    let value = value.filter(|value| !value.is_null())?;
    number(value).ok()
}

pub(crate) fn percent_text(percent: Rational) -> String {
    if percent.denominator() == 1 {
        return shown::percent(percent.numerator() as i64);
    }
    let words = [(fill::PERCENT, percent.to_float().into())];
    named(marks::MSG_PART_PERCENT_SHOWN, &words)
}

fn song_tempo(app: &App) -> Rational {
    let value = app.document.song().stored_value(SongSetting::TEMPO);
    rational(value).unwrap_or(Rational::whole(DEFAULT_TEMPO))
}

pub(crate) fn played_tempo(app: &App, scene: &Scene) -> Rational {
    let song = song_tempo(app);
    let percent = rational(scene.stored_value(SceneSetting::TEMPO));
    percent.map_or(song, |percent| percent_of(song, percent))
}

pub(crate) fn percent_and_tempo(percent: &str, tempo: Rational) -> String {
    let words = [
        (fill::PERCENT, percent.into()),
        (fill::TEMPO, tempo_text(tempo).as_str().into()),
    ];
    named(marks::MSG_TEMPO_PERCENT_SHOWN, &words)
}

fn scene_tempo_text(app: &App, percent: Option<Rational>) -> String {
    let song = song_tempo(app);
    // A scene with no tempo of its own plays the song's, which is its percent as written; shown as a set one is, so
    // that the number ENTER opens on is the one shown. A percentage of the song's tempo needs no mark that it comes from
    // the song.
    let Some(percent) = percent else {
        let as_written = percent_text(Rational::whole(AS_WRITTEN.into()));
        return percent_and_tempo(&as_written, song);
    };
    percent_and_tempo(&percent_text(percent), percent_of(song, percent))
}

fn change_tempo(app: &mut App, scene: &SceneRef, change: &Edit) {
    if let Edit::Number(percent) = change {
        scene.write(app, SceneSetting::TEMPO, Some(Data::whole(*percent)));
    }
}

fn tempo_field(app: &App, scene: &SceneRef) -> Field {
    let value = scene.stored_value(&app.document, SceneSetting::TEMPO);
    let percent = rational(value);
    let scene = *scene;
    let made = NumberField {
        label: labels::MSG_TEMPO_LABEL,
        number: percent.map(|percent| percent.to_float().round() as i64),
        lowest: Some(MIN_TEMPO_PERCENT),
        highest: Some(MAX_TEMPO_PERCENT),
        start: AS_WRITTEN,
        shown: Some(scene_tempo_text(app, percent)),
        ..NumberField::default()
    };
    Field::number(made)
        .with_clear(legends::MSG_FROM_SONG_WHAT)
        .on_change(move |app, change| change_tempo(app, &scene, change))
        .on_clear(move |app| scene.write(app, SceneSetting::TEMPO, None))
}
