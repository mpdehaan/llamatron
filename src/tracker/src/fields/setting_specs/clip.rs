// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Specs for the settings of a clip.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::{PatternOrderWords, SetSectionWords};
use llamatron_model::objects::choices::step_direction::StepDirection;
use llamatron_model::objects::clip;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::schema::tables::defaults::DEFAULT_MORPH_STYLE;
use llamatron_model::schema::tables::limits::MAX_CLIP_NAME_LENGTH;
use llamatron_model::schema::tables::settings::Plain;
use llamatron_strings::{errors, legends, messages};

use crate::dialogs::MessageDialog;
use crate::fields::field::{EndBehavior, Explanation};
use crate::fields::setting_spec::{ResetOption, SettingSpec};
use crate::fields::settings_target::{ClipRef, SettingsTarget};
use crate::prelude::*;

const TO_NONE: ResetOption =
    ResetOption { legend: marks::MSG_NONE_SHOWN, option: marks::MSG_NONE_SHOWN, description: "" };

pub static SETTINGS: &[SettingSpec<ClipRef>] = &[
    SettingSpec {
        title: Some(messages::MSG_RENAME_CLIP_PROMPT),
        max_length: MAX_CLIP_NAME_LENGTH as usize,
        reset: Some(ResetOption {
            legend: legends::MSG_FROM_PATTERN_WHAT,
            option: "",
            description: "",
        }),
        ..SettingSpec::hints(clip::NAME.id())
    },
    // The order and the morph's style are written whenever set, so the page names what each starts on itself.
    SettingSpec {
        omitted_default: Some(Plain::Text(PatternOrderWords::FORWARD)),
        ..SettingSpec::hints(clip::PATTERN_ORDER.id())
    },
    SettingSpec {
        title: Some(messages::MSG_PLAY_DIRECTION_TITLE),
        descriptions: Some(StepDirection::description_of),
        absent_text: Some(several_directions_text),
        reset: Some(ResetOption {
            legend: legends::MSG_FROM_PATTERN_WHAT,
            option: labels::MSG_PATTERN_DIRECTION_OPTION,
            description: legends::MSG_PATTERN_DIRECTION_WHAT,
        }),
        at_ends: EndBehavior::Wrap,
        ..SettingSpec::hints(clip::DIRECTION.id())
    },
    SettingSpec { store_with: Some(store_repeat), ..SettingSpec::hints(clip::REPEAT.id()) },
    SettingSpec::hints(clip::LOOP.id()),
    SettingSpec {
        reset: Some(TO_NONE),
        no_choices_explanation: Some(Explanation {
            title: errors::ERR_NO_OTHER_PATTERNS_TITLE,
            line: errors::ERR_ADD_ANOTHER_PATTERN,
        }),
        store_with: Some(store_morph),
        ..SettingSpec::hints(clip::MORPH_TO.id())
    },
    SettingSpec {
        omitted_default: Some(Plain::Text(DEFAULT_MORPH_STYLE)),
        ..SettingSpec::hints(clip::MORPH_STYLE.id())
    },
    SettingSpec::hints(clip::FOLLOW_ACTION.id()),
    SettingSpec {
        title: Some(messages::MSG_CLIP_SCALE_TITLE),
        reset: Some(ResetOption {
            legend: legends::MSG_FROM_SCENE_WHAT,
            option: labels::MSG_SCENE_OPTION,
            description: "",
        }),
        ..SettingSpec::hints(clip::SCALE.id())
    },
    SettingSpec {
        reset: Some(TO_NONE),
        no_choices_explanation: Some(Explanation {
            title: errors::ERR_NO_OTHER_TRACKS_TITLE,
            line: errors::ERR_ADD_ANOTHER_TRACK,
        }),
        store_with: Some(store_grab_track),
        ..SettingSpec::hints(clip::GRAB_TRACK.id())
    },
];

fn pattern_names(app: &App, clip: &ClipRef) -> Vec<String> {
    let slot = clip.clip_in(app.document.song());
    slot.map(|slot| slot.get(&clip::PATTERNS)).unwrap_or_default()
}

fn first_pattern(app: &App, clip: &ClipRef) -> String {
    pattern_names(app, clip).into_iter().next().unwrap_or_default()
}

fn several_directions_text(app: &App, clip: &ClipRef) -> Option<String> {
    let several = pattern_names(app, clip).len() > 1;
    several.then(|| marks::MSG_EACH_PATTERN_DIRECTION_SHOWN.to_string())
}

pub fn patterns_of_same_kind(app: &App, clip: &ClipRef) -> Vec<String> {
    let setlist = app.document.setlist();
    let first = setlist.pattern(&first_pattern(app, clip));
    let kind = first.map_or(TrackType::Normal, Pattern::kind);
    let mut names = Vec::new();
    for (name, _) in setlist.items(SetSectionWords::PATTERNS) {
        let pattern = setlist.pattern(name);
        if pattern.is_some_and(|pattern| pattern.kind() == kind) {
            names.push(name.clone());
        }
    }
    names
}

fn store_repeat(app: &mut App, clip: &ClipRef, repeat: Option<Data>) {
    app.document.set_clip_repeat(clip.scene, &clip.track, repeat);
}

fn store_morph(app: &mut App, clip: &ClipRef, pattern: Option<Data>) {
    app.document.set_clip_morph_to(clip.scene, &clip.track, pattern);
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
    let document = &app.document;
    let circle =
        name.as_deref().and_then(|name| document.grab_circle(clip.scene, &clip.track, name));
    match (name, circle) {
        (Some(name), Some(circle)) => refuse_circle(app, &name, &circle),
        _ => clip.write(app, clip::GRAB_TRACK.id(), chosen),
    }
}
