// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Specs for the settings of a clip.

use llamatron_model::file::data::Data;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::scene::Scene;
use llamatron_model::objects::song::ClipSlot;
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_model::schema::tables::defaults::{DEFAULT_FOLLOW_ACTION, DEFAULT_REPEAT};
use llamatron_model::schema::tables::limits::MAX_CLIP_NAME_LENGTH;
use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::file_format::{ClipSlotSetting, Direction, Section, SetlistSetting};
use llamatron_names::fill;
use llamatron_strings::{errors, labels, legends, marks, messages, named};

use crate::dialogs::MessageDialog;
use crate::fields::field::{EndBehavior, Explanation};
use crate::fields::setting_spec::{ChoiceLabels, Inherited, ResetOption, SettingSpec};
use crate::fields::settings_target::{ClipRef, SettingsTarget};
use crate::page_core::app::App;
use crate::widgets::controls::from_above::Above;

const TO_NONE: ResetOption = ResetOption {
    legend: marks::MSG_NONE_SHOWN,
    option: marks::MSG_NONE_SHOWN,
    description: "",
};

pub static SETTINGS: &[SettingSpec<ClipRef>] = &[
    SettingSpec {
        title: Some(messages::MSG_RENAME_CLIP_PROMPT),
        max_length: MAX_CLIP_NAME_LENGTH as usize,
        inherited: Some(Inherited {
            source: Above::Pattern,
            value: first_pattern,
        }),
        reset: Some(ResetOption {
            legend: legends::MSG_FROM_PATTERN_WHAT,
            option: "",
            description: "",
        }),
        ..SettingSpec::new(ClipSlotSetting::NAME, labels::MSG_NAME_LABEL)
    },
    SettingSpec {
        choice_labels: ChoiceLabels::Table(labels::MSG_PATTERN_ORDER_NAMES),
        ..SettingSpec::new(
            ClipSlotSetting::PATTERN_ORDER,
            labels::MSG_PATTERN_ORDER_LABEL,
        )
    },
    SettingSpec {
        title: Some(messages::MSG_PLAY_DIRECTION_TITLE),
        choice_labels: ChoiceLabels::Words,
        descriptions: Some(labels::MSG_DIRECTION_NAMES),
        inherited: Some(Inherited {
            source: Above::Pattern,
            value: pattern_direction,
        }),
        absent_text: Some(several_directions_text),
        reset: Some(ResetOption {
            legend: legends::MSG_FROM_PATTERN_WHAT,
            option: labels::MSG_PATTERN_DIRECTION_OPTION,
            description: legends::MSG_PATTERN_DIRECTION_WHAT,
        }),
        at_ends: EndBehavior::Wrap,
        ..SettingSpec::new(ClipSlotSetting::DIRECTION, labels::MSG_DIRECTION_LABEL)
    },
    SettingSpec {
        omitted_default: Some(Plain::Whole(DEFAULT_REPEAT)),
        store_with: Some(store_repeat),
        ..SettingSpec::new(ClipSlotSetting::REPEAT, labels::MSG_REPEAT_LABEL)
    },
    SettingSpec {
        omitted_default: Some(Plain::Flag(false)),
        ..SettingSpec::new(ClipSlotSetting::LOOP, labels::MSG_LOOP_LABEL)
    },
    SettingSpec {
        reset: Some(TO_NONE),
        choices: Some(morph_targets),
        no_choices_explanation: Some(Explanation {
            title: errors::ERR_NO_OTHER_PATTERNS_TITLE,
            line: errors::ERR_ADD_ANOTHER_PATTERN,
        }),
        store_with: Some(store_morph),
        ..SettingSpec::new(ClipSlotSetting::MORPH_TO, labels::MSG_MORPH_TO_LABEL)
    },
    SettingSpec::new(
        ClipSlotSetting::MORPH_STYLE,
        labels::MSG_MORPH_DIRECTION_LABEL,
    ),
    SettingSpec {
        choice_labels: ChoiceLabels::Table(labels::MSG_FOLLOW_ACTION_NAMES),
        inherited: Some(Inherited {
            source: Above::Set,
            value: default_follow_action,
        }),
        ..SettingSpec::new(
            ClipSlotSetting::FOLLOW_ACTION,
            labels::MSG_FOLLOW_ACTION_LABEL,
        )
    },
    SettingSpec {
        title: Some(messages::MSG_CLIP_SCALE_TITLE),
        inherited: Some(Inherited {
            source: Above::Scene,
            value: scale_above,
        }),
        reset: Some(ResetOption {
            legend: legends::MSG_FROM_SCENE_WHAT,
            option: labels::MSG_SCENE_OPTION,
            description: "",
        }),
        choices: Some(scales),
        ..SettingSpec::new(ClipSlotSetting::SCALE, labels::MSG_SCALE_LABEL)
    },
    SettingSpec {
        reset: Some(TO_NONE),
        choices: Some(other_tracks),
        no_choices_explanation: Some(Explanation {
            title: errors::ERR_NO_OTHER_TRACKS_TITLE,
            line: errors::ERR_ADD_ANOTHER_TRACK,
        }),
        store_with: Some(store_grab_track),
        ..SettingSpec::new(ClipSlotSetting::GRAB_TRACK, labels::MSG_GRAB_TRACK_LABEL)
    },
];

fn pattern_names(app: &App, clip: &ClipRef) -> Vec<String> {
    let slot = clip.clip_in(app.document.song());
    slot.map(ClipSlot::pattern_names).unwrap_or_default()
}

fn first_pattern(app: &App, clip: &ClipRef) -> String {
    pattern_names(app, clip)
        .into_iter()
        .next()
        .unwrap_or_default()
}

fn pattern_direction(app: &App, clip: &ClipRef) -> String {
    let setlist = app.document.setlist();
    let pattern = setlist.pattern(&first_pattern(app, clip));
    let direction = pattern.and_then(|pattern| pattern.direction());
    direction.unwrap_or_else(|| Direction::FORWARD.to_string())
}

fn several_directions_text(app: &App, clip: &ClipRef) -> Option<String> {
    let several = pattern_names(app, clip).len() > 1;
    several.then(|| marks::MSG_EACH_PATTERN_DIRECTION_SHOWN.to_string())
}

fn default_follow_action(app: &App, _clip: &ClipRef) -> String {
    let setlist = app.document.setlist();
    let value = setlist.stored_value(SetlistSetting::DEFAULT_FOLLOW_ACTION);
    let action = value.and_then(Data::as_str);
    action.unwrap_or(DEFAULT_FOLLOW_ACTION).to_string()
}

fn scale_above(app: &App, clip: &ClipRef) -> String {
    let scene = clip.scene_ref().scene_in(app.document.song());
    let scene_scale = scene.and_then(Scene::scale_name);
    let scale = scene_scale.or_else(|| app.document.song().scale_name());
    scale.unwrap_or_else(|| messages::MSG_NO_SCALE.to_string())
}

fn scales(app: &App, _clip: &ClipRef) -> Vec<String> {
    let scales = app.document.setlist().items(Section::SCALES);
    scales.iter().map(|(name, _)| name.clone()).collect()
}

fn other_tracks(app: &App, clip: &ClipRef) -> Vec<String> {
    let mut others = Vec::new();
    for name in app.document.song().track_names() {
        if name != clip.track {
            others.push(name.to_string());
        }
    }
    others
}

pub fn patterns_of_same_kind(app: &App, clip: &ClipRef) -> Vec<String> {
    let setlist = app.document.setlist();
    let first = setlist.pattern(&first_pattern(app, clip));
    let kind = first.map_or(TrackKind::Normal, Pattern::kind);
    let mut names = Vec::new();
    for (name, _) in setlist.items(Section::PATTERNS) {
        let pattern = setlist.pattern(name);
        if pattern.is_some_and(|pattern| pattern.kind() == kind) {
            names.push(name.clone());
        }
    }
    names
}

fn morph_targets(app: &App, clip: &ClipRef) -> Vec<String> {
    let own = pattern_names(app, clip);
    let mut others = patterns_of_same_kind(app, clip);
    others.retain(|name| !own.contains(name));
    others
}

fn store_repeat(app: &mut App, clip: &ClipRef, repeat: Option<Data>) {
    app.document
        .set_clip_repeat(clip.scene, &clip.track, repeat);
}

fn store_morph(app: &mut App, clip: &ClipRef, pattern: Option<Data>) {
    app.document
        .set_clip_morph_to(clip.scene, &clip.track, pattern);
}

fn refuse_circle(app: &mut App, chosen: &str, circle: &[String]) {
    let shown = circle.join(marks::MSG_CIRCLE_ARROW);
    let lines = vec![
        named(
            errors::ERR_GRAB_CIRCLE,
            &[
                (fill::TRACK, chosen.into()),
                (fill::CIRCLE, shown.as_str().into()),
            ],
        ),
        errors::ERR_REMOVE_OTHER_GRAB.to_string(),
    ];
    let dialog = MessageDialog::new(errors::ERR_CIRCULAR_GRAB_TITLE, lines);
    app.show_dialog(Box::new(dialog));
}

fn store_grab_track(app: &mut App, clip: &ClipRef, chosen: Option<Data>) {
    let name = chosen.as_ref().and_then(Data::as_text);
    let document = &app.document;
    let circle = name
        .as_deref()
        .and_then(|name| document.grab_circle(clip.scene, &clip.track, name));
    match (name, circle) {
        (Some(name), Some(circle)) => refuse_circle(app, &name, &circle),
        _ => clip.write(app, ClipSlotSetting::GRAB_TRACK, chosen),
    }
}
