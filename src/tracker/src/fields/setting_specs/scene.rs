// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Specs for the settings of a scene.

use llamatron_engine::units::percent_of;
use llamatron_math::rational::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::groove_choice::GrooveChoice;
use llamatron_model::objects::scene::{Scene, SceneField};
use llamatron_model::objects::song::Song;
use llamatron_model::schema::validation::number;
use llamatron_names::fill;
use llamatron_strings::fill::shortest_float;
use llamatron_strings::{labels, legends, marks, messages, named, names, shown};

use crate::fields::field::{Edit, Field, NumberField};
use crate::fields::pickers::{groove_answer, groove_question, AS_WRITTEN};
use crate::fields::question::Question;
use crate::fields::setting_spec::{ResetOption, SettingSpec};
use crate::fields::settings_target::{SceneRef, SettingsTarget};
use crate::page_core::app::App;
use crate::widgets::controls::from_above::{Above, FromAbove};

pub static SETTINGS: &[SettingSpec<SceneRef>] = &[
    SettingSpec {
        title: Some(messages::MSG_RENAME_SCENE_PROMPT),
        taken_names: Some(other_scene_names),
        prompt_initial: Some(scene_name),
        ..SettingSpec::hints(SceneField::Name)
    },
    SettingSpec {
        none_label: Some(marks::MSG_NONE_SHOWN),
        ..SettingSpec::hints(SceneField::Section)
    },
    SettingSpec::hints(SceneField::Repeat),
    SettingSpec::hints(SceneField::LaunchTogether),
    SettingSpec {
        title: Some(messages::MSG_SCENE_SCALE_TITLE),
        reset: Some(ResetOption {
            legend: legends::MSG_FROM_SONG_WHAT,
            option: labels::MSG_SONG_OPTION,
            description: "",
        }),
        ..SettingSpec::hints(SceneField::Scale)
    },
    SettingSpec {
        build_with: Some(groove_field),
        ..SettingSpec::hints(SceneField::Groove)
    },
    SettingSpec {
        build_with: Some(tempo_field),
        ..SettingSpec::hints(SceneField::Tempo)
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

fn groove_text(song: &Song, scene: &Scene) -> String {
    match scene.groove() {
        None => {
            let song_groove = song.groove();
            let from_song = FromAbove {
                value: &song_groove,
                above: Above::Song,
            };
            from_song.shown()
        }
        Some(GrooveChoice::Without) => marks::MSG_GROOVE_OFF_SHOWN.to_string(),
        Some(GrooveChoice::Named(name)) => name,
    }
}

fn scene_groove_question(app: &App, scene: &SceneRef) -> Question {
    let current = scene.stored_value(&app.document, SceneField::Groove);
    groove_question(
        app,
        messages::MSG_SCENE_GROOVE_TITLE,
        labels::MSG_SONG_OPTION,
        current.as_ref(),
    )
}

fn change_groove(app: &mut App, scene: &SceneRef, change: &Edit) {
    if let Edit::Choice(chosen) = change {
        scene.write(app, SceneField::Groove, groove_answer(chosen));
    }
}

fn groove_field(app: &App, scene: &SceneRef) -> Field {
    let song = app.document.song();
    let held = scene.scene_in(song);
    let shown = held.map(|held| groove_text(song, held));
    let scene = *scene;
    let label = SceneField::Groove.row().map_or("", |row| row.label);
    Field::stepped_picker(label, &shown.unwrap_or_default())
        .with_clear(legends::MSG_FROM_SONG_WHAT)
        .with_stepped_question(move |app| scene_groove_question(app, &scene))
        .on_change(move |app, change| change_groove(app, &scene, change))
        .on_clear(move |app| scene.write(app, SceneField::Groove, None))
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
    app.document.song().tempo()
}

pub(crate) fn played_tempo(app: &App, scene: &Scene) -> Rational {
    let song = song_tempo(app);
    let percent = scene.tempo_percent();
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
        scene.write(app, SceneField::Tempo, Some(Data::whole(*percent)));
    }
}

fn tempo_field(app: &App, scene: &SceneRef) -> Field {
    let Some(facts) = scene.row_facts(&app.document, SceneField::Tempo) else {
        return Field::fixed("", "");
    };
    let value = scene.stored_value(&app.document, SceneField::Tempo);
    let percent = rational(value.as_ref());
    let scene = *scene;
    let made = NumberField {
        label: facts.label,
        number: percent.map(|percent| percent.to_float().round() as i64),
        lowest: facts.range.map(|(lowest, _)| lowest),
        highest: facts.range.map(|(_, highest)| highest),
        start: AS_WRITTEN,
        shown: Some(scene_tempo_text(app, percent)),
        ..NumberField::default()
    };
    Field::number(made)
        .with_clear(legends::MSG_FROM_SONG_WHAT)
        .on_change(move |app, change| change_tempo(app, &scene, change))
        .on_clear(move |app| scene.write(app, SceneField::Tempo, None))
}
