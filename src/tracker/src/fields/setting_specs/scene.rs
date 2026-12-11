// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Specs for the settings of a scene.

use llamatron_core::editing::above::InheritedFrom;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::groove_choice::GrooveChoice;
use llamatron_model::objects::scene::{self, Scene};
use llamatron_model::objects::song::{self, Song};
use llamatron_strings::{legends, messages, names};

use crate::fields::field::{Clearing, Edit, Field};
use crate::fields::pickers::{groove_answer, groove_question};
use crate::fields::question::Question;
use crate::fields::setting_spec::{ResetOption, SettingSpec};
use crate::fields::settings_target::{SceneRef, SettingsTarget};
use crate::prelude::*;
use crate::widgets::controls::from_above::InheritedLabel;

pub static SETTINGS: &[SettingSpec<SceneRef>] = &[
    SettingSpec {
        title: Some(messages::MSG_RENAME_SCENE_PROMPT),
        prompt_initial: Some(scene_name),
        ..SettingSpec::hints(scene::NAME.id())
    },
    SettingSpec {
        none_label: Some(marks::MSG_NONE_SHOWN),
        ..SettingSpec::hints(scene::SECTION.id())
    },
    SettingSpec {
        title: Some(messages::MSG_SCENE_SCALE_TITLE),
        reset: Some(ResetOption {
            legend: legends::MSG_FROM_SONG_WHAT,
            option: labels::MSG_SONG_OPTION,
            description: "",
        }),
        ..SettingSpec::hints(scene::SCALE.id())
    },
    SettingSpec { build_with: Some(groove_field), ..SettingSpec::hints(scene::GROOVE.id()) },
    SettingSpec::whole_span(scene::DENSITY.over.id()),
    SettingSpec::whole_span(scene::ARTICULATE.over.id()),
];

pub(crate) fn scene_name(app: &App, scene: &SceneRef) -> String {
    let own = scene.scene_in(app.document.song()).and_then(|scene| scene.own(&scene::NAME));
    own.unwrap_or_else(|| {
        let number = scene.index + 1;
        named(names::MSG_NEW_SCENE_NAME, &[(fill::NUMBER, number.into())])
    })
}

fn groove_text(song: &Song, scene: &Scene) -> String {
    match scene.own(&scene::GROOVE) {
        None => {
            let song_groove = song.get(&song::GROOVE);
            let from_song = InheritedLabel { value: &song_groove, above: InheritedFrom::Song };
            from_song.shown()
        }
        Some(GrooveChoice::Without) => marks::MSG_GROOVE_OFF_SHOWN.to_string(),
        Some(GrooveChoice::Named(name)) => name,
    }
}

fn scene_groove_question(app: &App, scene: &SceneRef) -> Question {
    let current = scene.stored_value(&app.document, scene::GROOVE.id());
    groove_question(
        app,
        messages::MSG_SCENE_GROOVE_TITLE,
        labels::MSG_SONG_OPTION,
        current.as_ref(),
    )
}

fn change_groove(app: &mut App, scene: &SceneRef, change: &Edit) {
    if let Edit::Choice(chosen) = change {
        scene.write(app, scene::GROOVE.id(), groove_answer(chosen));
    }
}

fn groove_field(app: &App, scene: &SceneRef) -> Field {
    let song = app.document.song();
    let held = scene.scene_in(song);
    let shown = held.map(|held| groove_text(song, held));
    let scene = *scene;
    let label = scene::GROOVE.label();
    Field::stepped_picker(label, &shown.unwrap_or_default())
        .with_clear(Clearing::Reset)
        .with_stepped_question(move |app| scene_groove_question(app, &scene))
        .on_change(move |app, change| change_groove(app, &scene, change))
        .on_clear(move |app| scene.write(app, scene::GROOVE.id(), None))
}
