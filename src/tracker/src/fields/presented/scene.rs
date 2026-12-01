// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a scene's settings are shown: its name, which no other scene of the song may have, its section, how often it
//! repeats, whether its clips launch together, and its scale, groove and tempo, each the song's where the scene has
//! none of its own.

use llamatron_engine::units::{percent_of, DEFAULT_TEMPO};
use llamatron_math::rational::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::song::{Scene, Song};
use llamatron_model::schema::checking::number;
use llamatron_model::schema::tables::defaults::DEFAULT_REPEAT;
use llamatron_model::schema::tables::file_format::{SceneSetting, Section, SongSetting};
use llamatron_model::schema::tables::limits::{MAX_TEMPO_PERCENT, MIN_TEMPO_PERCENT};
use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::{file_format, fill};
use llamatron_strings::fill::shortest_float;
use llamatron_strings::{labels, legends, marks, messages, named, names};

use crate::fields::field::{Field, NumberField};
use crate::fields::handlers::Change;
use crate::fields::owner::{Owner, SceneRef};
use crate::fields::pickers::{groove_answer, groove_asked, percent_shown, AS_WRITTEN};
use crate::fields::presentation::{GivenBack, Inherited, Presentation};
use crate::fields::question::Question;
use crate::ui::app::App;
use crate::widgets::controls::from_above::{Above, FromAbove};

pub static SETTINGS: &[Presentation<SceneRef>] = &[
    Presentation {
        title: Some(messages::MSG_RENAME_SCENE_PROMPT),
        taken: Some(other_scene_names),
        typed_over: Some(scene_name),
        ..Presentation::of(SceneSetting::NAME, labels::MSG_NAME_LABEL)
    },
    Presentation {
        none_shown: Some(marks::MSG_NONE_SHOWN),
        ..Presentation::of(SceneSetting::SECTION, labels::MSG_SCENE_SECTION_LABEL)
    },
    Presentation {
        left_out: Some(Plain::Whole(DEFAULT_REPEAT)),
        ..Presentation::of(SceneSetting::REPEAT, labels::MSG_REPEAT_LABEL)
    },
    Presentation {
        left_out: Some(Plain::Flag(true)),
        ..Presentation::of(
            SceneSetting::LAUNCH_TOGETHER,
            labels::MSG_LAUNCH_TOGETHER_LABEL,
        )
    },
    Presentation {
        title: Some(messages::MSG_SCENE_SCALE_TITLE),
        inherited: Some(Inherited {
            above: Above::Song,
            value: songs_scale,
        }),
        given_back: Some(GivenBack {
            legend: legends::MSG_FROM_SONG_WHAT,
            option: labels::MSG_SONG_OPTION,
            described: "",
        }),
        offered: Some(scales),
        ..Presentation::of(SceneSetting::SCALE, labels::MSG_SCALE_LABEL)
    },
    Presentation {
        made: Some(groove_field),
        ..Presentation::of(SceneSetting::GROOVE, labels::MSG_GROOVE_LABEL)
    },
    Presentation {
        made: Some(tempo_field),
        ..Presentation::of(SceneSetting::TEMPO, labels::MSG_TEMPO_LABEL)
    },
];

/// The scene's name: its own, or the one a scene at its place is called by until it is given one.
pub(crate) fn scene_name(app: &App, scene: &SceneRef) -> String {
    let own = scene
        .scene_in(app.document.song())
        .and_then(Scene::get_name);
    own.unwrap_or_else(|| {
        let number = scene.index + 1;
        named(names::MSG_NEW_SCENE_NAME, &[(fill::NUMBER, number.into())])
    })
}

/// The names of the song's other scenes, which a new name for the scene cannot be.
fn other_scene_names(app: &App, scene: &SceneRef) -> Vec<String> {
    let mut names = Vec::new();
    for (place, other) in app.document.song().scenes().iter().enumerate() {
        if place != scene.index {
            names.extend(other.get_name());
        }
    }
    names
}

/// The scale a scene that sets none plays in: the song's, or none.
fn songs_scale(app: &App, _scene: &SceneRef) -> String {
    let scale = app.document.song().get_scale_name();
    scale.unwrap_or_else(|| messages::MSG_NO_SCALE.to_string())
}

/// The set's scales.
fn scales(app: &App, _scene: &SceneRef) -> Vec<String> {
    let scales = app.document.get_setlist().items(Section::SCALES);
    scales.iter().map(|(name, _)| name.clone()).collect()
}

/// The groove a scene's field shows: its own, off, or the song's where it has none.
fn groove_shown(song: &Song, scene: &Scene) -> String {
    match scene.get_written(SceneSetting::GROOVE) {
        None | Some(Data::Null) => {
            let written = song.get_written(SongSetting::GROOVE);
            let song_groove = written.and_then(Data::as_str);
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

/// ENTER on the Groove: a picker of the grooves, the song's first and off after it.
fn scene_groove_asked(app: &App, scene: &SceneRef) -> Question {
    let current = scene.written(&app.document, SceneSetting::GROOVE);
    groove_asked(
        app,
        messages::MSG_SCENE_GROOVE_TITLE,
        labels::MSG_SONG_OPTION,
        current,
    )
}

/// The Groove chosen in its picker or stepped through it.
fn change_groove(app: &mut App, scene: &SceneRef, change: &Change) {
    if let Change::Chosen(chosen) = change {
        scene.write(app, SceneSetting::GROOVE, groove_answer(chosen));
    }
}

/// The scene's Groove: the song's, off, or a groove by name, chosen in a picker that `[` and `]` step through.
fn groove_field(app: &App, scene: &SceneRef) -> Field {
    let song = app.document.song();
    let held = scene.scene_in(song);
    let shown = held.map(|held| groove_shown(song, held));
    let scene = *scene;
    Field::custom(labels::MSG_GROOVE_LABEL, &shown.unwrap_or_default())
        .with_adjust()
        .with_enter(legends::What::CHOOSE)
        .with_clear(legends::MSG_FROM_SONG_WHAT)
        .asks_and_steps(move |app| scene_groove_asked(app, &scene))
        .on_change(move |app, change| change_groove(app, &scene, change))
        .on_clear(move |app| scene.write(app, SceneSetting::GROOVE, None))
}

/// A tempo as text, whole where it is, as 120 or 120.5.
pub(crate) fn tempo_text(tempo: Rational) -> String {
    if tempo.denominator() == 1 {
        tempo.numerator().to_string()
    } else {
        shortest_float(tempo.to_float())
    }
}

/// A number a scene or a song writes, where it writes one.
pub(crate) fn rational(value: Option<&Data>) -> Option<Rational> {
    let written = value.filter(|value| !value.is_null())?;
    number(written).ok()
}

/// A percentage as a tempo's field shows it, whole where it is.
pub(crate) fn percent_text(percent: Rational) -> String {
    if percent.denominator() == 1 {
        return percent_shown(percent.numerator() as i64);
    }
    let words = [(fill::PERCENT, percent.to_float().into())];
    named(marks::MSG_PART_PERCENT_SHOWN, &words)
}

/// The song's tempo.
fn song_tempo(app: &App) -> Rational {
    let written = app.document.song().get_written(SongSetting::TEMPO);
    rational(written).unwrap_or(Rational::whole(DEFAULT_TEMPO))
}

/// The tempo a scene plays at: the song's, scaled by its own percentage where it has one.
pub(crate) fn played_tempo(app: &App, scene: &Scene) -> Rational {
    let song = song_tempo(app);
    let percent = rational(scene.get_written(SceneSetting::TEMPO));
    percent.map_or(song, |percent| percent_of(song, percent))
}

/// A percent of a tempo with the tempo it makes, as a field shows it.
pub(crate) fn percent_and_tempo(percent: &str, tempo: Rational) -> String {
    let words = [
        (fill::PERCENT, percent.into()),
        (fill::TEMPO, tempo_text(tempo).as_str().into()),
    ];
    named(marks::MSG_TEMPO_PERCENT_SHOWN, &words)
}

/// What the scene's Tempo shows: its percent of the song's with the tempo it plays at, or the song's own.
fn tempo_shown(app: &App, percent: Option<Rational>) -> String {
    let song = song_tempo(app);
    let Some(percent) = percent else {
        let words = [(fill::TEMPO, tempo_text(song).as_str().into())];
        let tempo = named(marks::MSG_TEMPO_SHOWN, &words);
        let from_song = FromAbove {
            value: &tempo,
            above: Above::Song,
        };
        return from_song.shown();
    };
    percent_and_tempo(&percent_text(percent), percent_of(song, percent))
}

/// The Tempo typed or stepped, a percent of the song's.
fn change_tempo(app: &mut App, scene: &SceneRef, change: &Change) {
    if let Change::Number(percent) = change {
        scene.write(app, SceneSetting::TEMPO, Some(Data::whole(*percent)));
    }
}

/// The scene's Tempo: a percent of the song's, shown with the tempo it plays at, or the song's own.
fn tempo_field(app: &App, scene: &SceneRef) -> Field {
    let written = scene.written(&app.document, SceneSetting::TEMPO);
    let percent = rational(written);
    let scene = *scene;
    let made = NumberField {
        label: labels::MSG_TEMPO_LABEL,
        number: percent.map(|percent| percent.to_float().round() as i64),
        lowest: Some(MIN_TEMPO_PERCENT),
        highest: Some(MAX_TEMPO_PERCENT),
        start: AS_WRITTEN,
        shown: Some(tempo_shown(app, percent)),
        ..NumberField::default()
    };
    Field::number(made)
        .with_clear(legends::MSG_FROM_SONG_WHAT)
        .on_change(move |app, change| change_tempo(app, &scene, change))
        .on_clear(move |app| scene.write(app, SceneSetting::TEMPO, None))
}
