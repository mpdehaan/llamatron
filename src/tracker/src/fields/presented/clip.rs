// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a clip's settings are shown: where each takes its value from where the clip has none, what its picker offers,
//! and what storing it does where that is more than writing it.

use llamatron_model::file::data::Data;
use llamatron_model::objects::song::{ClipSlot, Scene};
use llamatron_model::schema::tables::defaults::{DEFAULT_FOLLOW_ACTION, DEFAULT_REPEAT};
use llamatron_model::schema::tables::file_format::{
    ClipSlotSetting, Direction, Section, SetlistSetting,
};
use llamatron_model::schema::tables::limits::MAX_CLIP_NAME_LENGTH;
use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::fill;
use llamatron_strings::{errors, labels, legends, marks, messages, named};

use crate::dialogs::MessageDialog;
use crate::fields::field::{AtTheEnds, Explained};
use crate::fields::owner::Owner;
use crate::fields::presentation::{GivenBack, Inherited, Names, Presentation};
use crate::ui::app::App;
use crate::widgets::controls::from_above::Above;

/// Bksp, and a picker's first row, giving a setting back to nothing.
const TO_NONE: GivenBack = GivenBack {
    legend: marks::MSG_NONE_SHOWN,
    option: marks::MSG_NONE_SHOWN,
    described: "",
};

pub static SETTINGS: &[Presentation] = &[
    Presentation {
        title: Some(messages::MSG_RENAME_CLIP_PROMPT),
        longest: MAX_CLIP_NAME_LENGTH as usize,
        inherited: Some(Inherited {
            above: Above::Pattern,
            value: first_pattern,
        }),
        given_back: Some(GivenBack {
            legend: legends::MSG_FROM_PATTERN_WHAT,
            option: "",
            described: "",
        }),
        ..Presentation::of(ClipSlotSetting::NAME, labels::MSG_NAME_LABEL)
    },
    Presentation {
        names: Names::Table(labels::MSG_PATTERN_ORDER_NAMES),
        ..Presentation::of(
            ClipSlotSetting::PATTERN_ORDER,
            labels::MSG_PATTERN_ORDER_LABEL,
        )
    },
    Presentation {
        title: Some(messages::MSG_PLAY_DIRECTION_TITLE),
        names: Names::Words,
        descriptions: Some(labels::MSG_DIRECTION_NAMES),
        inherited: Some(Inherited {
            above: Above::Pattern,
            value: pattern_direction,
        }),
        absent: Some(each_patterns_direction),
        given_back: Some(GivenBack {
            legend: legends::MSG_FROM_PATTERN_WHAT,
            option: labels::MSG_PATTERN_DIRECTION_OPTION,
            described: legends::MSG_PATTERN_DIRECTION_WHAT,
        }),
        ends: AtTheEnds::GoRound,
        ..Presentation::of(ClipSlotSetting::DIRECTION, labels::MSG_DIRECTION_LABEL)
    },
    Presentation {
        left_out: Some(Plain::Whole(DEFAULT_REPEAT)),
        storing: Some(store_repeat),
        ..Presentation::of(ClipSlotSetting::REPEAT, labels::MSG_REPEAT_LABEL)
    },
    Presentation {
        left_out: Some(Plain::Flag(false)),
        ..Presentation::of(ClipSlotSetting::LOOP, labels::MSG_LOOP_LABEL)
    },
    Presentation {
        given_back: Some(TO_NONE),
        offered: Some(patterns_to_morph_to),
        nothing_offered: Some(Explained {
            title: errors::ERR_NO_OTHER_PATTERNS_TITLE,
            line: errors::ERR_ADD_ANOTHER_PATTERN,
        }),
        storing: Some(store_morph),
        ..Presentation::of(ClipSlotSetting::MORPH_TO, labels::MSG_MORPH_TO_LABEL)
    },
    Presentation::of(
        ClipSlotSetting::MORPH_STYLE,
        labels::MSG_MORPH_DIRECTION_LABEL,
    ),
    Presentation {
        names: Names::Table(labels::MSG_FOLLOW_ACTION_NAMES),
        inherited: Some(Inherited {
            above: Above::Set,
            value: sets_follow_action,
        }),
        ..Presentation::of(
            ClipSlotSetting::FOLLOW_ACTION,
            labels::MSG_FOLLOW_ACTION_LABEL,
        )
    },
    Presentation {
        title: Some(messages::MSG_CLIP_SCALE_TITLE),
        inherited: Some(Inherited {
            above: Above::Scene,
            value: scale_above,
        }),
        given_back: Some(GivenBack {
            legend: legends::MSG_FROM_SCENE_WHAT,
            option: labels::MSG_SCENE_OPTION,
            described: "",
        }),
        offered: Some(scales),
        ..Presentation::of(ClipSlotSetting::SCALE, labels::MSG_SCALE_LABEL)
    },
    Presentation {
        given_back: Some(TO_NONE),
        offered: Some(other_tracks),
        nothing_offered: Some(Explained {
            title: errors::ERR_NO_OTHER_TRACKS_TITLE,
            line: errors::ERR_ADD_ANOTHER_TRACK,
        }),
        storing: Some(store_grab_track),
        ..Presentation::of(ClipSlotSetting::GRAB_TRACK, labels::MSG_GRAB_TRACK_LABEL)
    },
];

/// The scene of a clip that owns settings.
fn scene_of<'a>(app: &'a App, owner: &Owner) -> Option<&'a Scene> {
    let Owner::Clip(index, _) = owner else {
        return None;
    };
    app.document.song().scenes().get(*index)
}

/// The clip that owns settings, where the owner is one the song still has.
pub fn clip_of<'a>(app: &'a App, owner: &Owner) -> Option<&'a ClipSlot> {
    let Owner::Clip(_, track) = owner else {
        return None;
    };
    scene_of(app, owner)?.get_clip_slot(track)
}

/// The clip's patterns, in its list's order.
fn pattern_names(app: &App, owner: &Owner) -> Vec<String> {
    clip_of(app, owner)
        .map(ClipSlot::get_pattern_names)
        .unwrap_or_default()
}

fn first_pattern(app: &App, owner: &Owner) -> String {
    pattern_names(app, owner)
        .into_iter()
        .next()
        .unwrap_or_default()
}

/// The direction the clip's one pattern plays its steps in.
fn pattern_direction(app: &App, owner: &Owner) -> String {
    let setlist = app.document.get_setlist();
    let pattern = setlist.get_pattern(&first_pattern(app, owner));
    let direction = pattern.and_then(|pattern| pattern.get_direction());
    direction.unwrap_or_else(|| Direction::FORWARD.to_string())
}

/// What Step direction shows for a clip of several patterns that sets none: each pattern plays its own.
fn each_patterns_direction(app: &App, owner: &Owner) -> Option<String> {
    let several = pattern_names(app, owner).len() > 1;
    several.then(|| marks::MSG_EACH_PATTERN_DIRECTION_SHOWN.to_string())
}

/// The follow action the set gives a clip that sets none.
fn sets_follow_action(app: &App, _owner: &Owner) -> String {
    let setlist = app.document.get_setlist();
    let written = setlist.get_written(SetlistSetting::DEFAULT_FOLLOW_ACTION);
    let action = written.and_then(Data::as_str);
    action.unwrap_or(DEFAULT_FOLLOW_ACTION).to_string()
}

/// The scale a clip that sets none plays in: its scene's, else the song's, else none.
fn scale_above(app: &App, owner: &Owner) -> String {
    let scene_scale = scene_of(app, owner).and_then(Scene::get_scale_name);
    let scale = scene_scale.or_else(|| app.document.song().get_scale_name());
    scale.unwrap_or_else(|| messages::MSG_NO_SCALE.to_string())
}

/// The set's scales.
fn scales(app: &App, _owner: &Owner) -> Vec<String> {
    let scales = app.document.get_setlist().items(Section::SCALES);
    scales.iter().map(|(name, _)| name.clone()).collect()
}

/// The song's tracks a clip can grab from: every track but its own.
fn other_tracks(app: &App, owner: &Owner) -> Vec<String> {
    let Owner::Clip(_, own) = owner else {
        return Vec::new();
    };
    let mut others = Vec::new();
    for name in app.document.song().track_names() {
        if name != own {
            others.push(name.to_string());
        }
    }
    others
}

/// The set's patterns that can share the clip's list: drum patterns for a clip of drums, and the others for one of
/// notes.
pub fn patterns_of_the_clips_kind(app: &App, owner: &Owner) -> Vec<String> {
    let setlist = app.document.get_setlist();
    let first = setlist.get_pattern(&first_pattern(app, owner));
    let drum = first.is_some_and(|pattern| pattern.is_drum());
    let mut names = Vec::new();
    for (name, _) in setlist.items(Section::PATTERNS) {
        let pattern = setlist.get_pattern(name);
        if pattern.is_some_and(|pattern| pattern.is_drum() == drum) {
            names.push(name.clone());
        }
    }
    names
}

/// The patterns a clip can morph to: those of its kind outside its own list.
fn patterns_to_morph_to(app: &App, owner: &Owner) -> Vec<String> {
    let own = pattern_names(app, owner);
    let mut others = patterns_of_the_clips_kind(app, owner);
    others.retain(|name| !own.contains(name));
    others
}

/// Store how many times the clip repeats; a clip that no longer repeats loses its morph.
fn store_repeat(app: &mut App, owner: &Owner, repeat: Option<Data>) {
    let repeats = repeat.is_some();
    owner.write(app, ClipSlotSetting::REPEAT, repeat);
    if !repeats {
        owner.write(app, ClipSlotSetting::MORPH_TO, None);
        owner.write(app, ClipSlotSetting::MORPH_STYLE, None);
    }
}

/// Store the pattern the clip morphs to; none takes the morph's direction away with it.
fn store_morph(app: &mut App, owner: &Owner, pattern: Option<Data>) {
    let morphs = pattern.is_some();
    owner.write(app, ClipSlotSetting::MORPH_TO, pattern);
    if !morphs {
        owner.write(app, ClipSlotSetting::MORPH_STYLE, None);
    }
}

/// The track a clip of a scene grabs from, where it grabs.
fn grabbed_track<'a>(app: &'a App, index: usize, track: &str) -> Option<&'a str> {
    let scene = app.document.song().scenes().get(index)?;
    let clip = scene.get_clip_slot(track)?;
    clip.get_written(ClipSlotSetting::GRAB_TRACK)?.as_str()
}

/// The circle a clip on a track of a scene grabbing from another track would make, the tracks in order from the track
/// itself back to it, or None where the grabs end without coming back.
pub fn grab_circle(app: &App, index: usize, track: &str, other: &str) -> Option<Vec<String>> {
    let mut circle = vec![track.to_string(), other.to_string()];
    let mut current = other.to_string();
    while let Some(next) = grabbed_track(app, index, &current) {
        if next == track {
            circle.push(track.to_string());
            return Some(circle);
        }
        if circle.iter().any(|each| each == next) {
            return None;
        }
        circle.push(next.to_string());
        current = next.to_string();
    }
    None
}

/// Say, in a dialog, the circle a grab would go round in.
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

/// Store the track the clip grabs from, or none; a grab that would go round in a circle is refused, in a dialog naming
/// the circle.
fn store_grab_track(app: &mut App, owner: &Owner, chosen: Option<Data>) {
    let Owner::Clip(index, track) = owner else {
        return;
    };
    let name = chosen.as_ref().and_then(Data::as_text);
    let circle = name
        .as_deref()
        .and_then(|name| grab_circle(app, *index, track, name));
    match (name, circle) {
        (Some(name), Some(circle)) => refuse_circle(app, &name, &circle),
        _ => owner.write(app, ClipSlotSetting::GRAB_TRACK, chosen),
    }
}
