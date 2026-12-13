// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Specs for the settings of a clip.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::clip;
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};
use llamatron_strings::errors;

use crate::dialogs::MessageDialog;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{ClipRef, SettingsTarget};
use crate::prelude::*;

pub(crate) static SETTINGS: &[SettingSpec<ClipRef>] = &[SettingSpec {
    store_with: Some(store_grab_track),
    ..SettingSpec::hints(clip::GRAB_TRACK.id())
}];

fn pattern_names(app: &App, clip: &ClipRef) -> Vec<String> {
    let slot = clip.clip_in(app.session.document.song());
    slot.map(|slot| slot.get(&clip::PATTERNS)).unwrap_or_default()
}

fn first_pattern(app: &App, clip: &ClipRef) -> String {
    pattern_names(app, clip).into_iter().next().unwrap_or_default()
}

pub(crate) fn patterns_of_same_kind(app: &App, clip: &ClipRef) -> Vec<String> {
    let setlist = app.session.document.setlist();
    let first = setlist.pattern(&first_pattern(app, clip));
    let kind = first.map_or(TrackType::Normal, |pattern| pattern.get(&TRACK_TYPE));
    let mut names = Vec::new();
    for (name, _) in setlist.items(SetSectionWords::PATTERNS) {
        let pattern = setlist.pattern(name);
        if pattern.is_some_and(|pattern| pattern.get(&TRACK_TYPE) == kind) {
            names.push(name.clone());
        }
    }
    names
}

fn refuse_circle(app: &mut App, chosen: &str, circle: &[String]) {
    let shown = circle.join(marks::MSG_CIRCLE_ARROW);
    let lines = vec![
        named(
            errors::ERR_GRAB_CIRCLE,
            &[(fill::TRACK, chosen.into()), (fill::CIRCLE, shown.as_str().into())],
        ),
        errors::ERR_REMOVE_OTHER_GRAB.to_string(),
    ];
    let dialog = MessageDialog::new(errors::ERR_CIRCULAR_GRAB_TITLE, lines);
    app.show_dialog(Box::new(dialog));
}

fn store_grab_track(app: &mut App, clip: &ClipRef, chosen: Option<Data>) {
    let name = chosen.as_ref().and_then(Data::as_text);
    let document = &app.session.document;
    let circle =
        name.as_deref().and_then(|name| document.grab_circle(clip.scene, &clip.track, name));
    match (name, circle) {
        (Some(name), Some(circle)) => refuse_circle(app, &name, &circle),
        _ => clip.write(app, clip::GRAB_TRACK.id(), chosen),
    }
}
