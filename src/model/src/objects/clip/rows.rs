// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The clip's description as its page shows it: each setting's row, with its label, its value, the values it allows
//! and where its value comes from when the clip leaves it out, worked out where the clip stands.

use llamatron_core::editing::above::{InheritedFrom, InheritedValue};
use llamatron_core::editing::allowed::{AllowedValues, ShownChoice};
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::format::Format;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::row::SettingRow;
use llamatron_core::editing::shown::Visibility;
use llamatron_strings::{labels, messages};

use super::{ClipField, ClipSlot};
use crate::file::constants::file_format::SetSectionWords;
use crate::objects::choices::follow_action::FollowAction;
use crate::objects::choices::pattern_order::PatternOrder;
use crate::objects::named_choice::shown_name_of;
use crate::objects::pattern::DIRECTION;
use crate::objects::row_choices::{
    described_choices, described_range, plain_choices, ChoiceNaming,
};
use crate::objects::scene;
use crate::objects::setlist::Setlist;
use crate::objects::song::Song;
use crate::objects::track_kind::TrackKind;

/// Where a clip stands: its set, its song, its scene's place in the song and its track.
pub struct ClipContext<'a> {
    pub set: &'a Setlist,
    pub song: &'a Song,
    pub scene: usize,
    pub track: &'a str,
}

impl ClipField {
    /// How a page shows the field's value where it is a whole number.
    fn format(self) -> Format {
        Format::plain()
    }

    /// The field's row on the clip's page; None for a field its page draws in a tab of its own, its loudness, its
    /// shapes, its patterns, its chains and the draws it starts again.
    pub fn row<'a>(self) -> Option<SettingRow<ClipSlot, ClipContext<'a>>> {
        let (label, allowed, control) = match self {
            ClipField::Name => (labels::MSG_NAME_LABEL, AllowedValues::Text, ControlKind::Typed),
            ClipField::PatternOrder => (
                labels::MSG_PATTERN_ORDER_LABEL,
                AllowedValues::OneOf(pattern_orders),
                ControlKind::Chosen,
            ),
            ClipField::Direction => {
                (labels::MSG_DIRECTION_LABEL, AllowedValues::OneOf(directions), ControlKind::Chosen)
            }
            ClipField::Repeat => (
                labels::MSG_REPEAT_LABEL,
                described_range(ClipField::Repeat.described()),
                ControlKind::Stepped,
            ),
            ClipField::Loop => {
                (labels::MSG_LOOP_LABEL, AllowedValues::YesOrNo, ControlKind::Toggle)
            }
            ClipField::MorphTo => (
                labels::MSG_MORPH_TO_LABEL,
                AllowedValues::OneOf(morph_targets),
                ControlKind::Picked,
            ),
            ClipField::MorphStyle => (
                labels::MSG_MORPH_DIRECTION_LABEL,
                AllowedValues::OneOf(morph_styles),
                ControlKind::Chosen,
            ),
            ClipField::FollowAction => (
                labels::MSG_FOLLOW_ACTION_LABEL,
                AllowedValues::OneOf(follow_actions),
                ControlKind::Chosen,
            ),
            ClipField::Scale => {
                (labels::MSG_SCALE_LABEL, AllowedValues::OneOf(scales), ControlKind::Picked)
            }
            ClipField::GrabTrack => (
                labels::MSG_GRAB_TRACK_LABEL,
                AllowedValues::OneOf(other_tracks),
                ControlKind::Picked,
            ),
            _ => return None,
        };
        Some(SettingRow {
            label,
            short_label: None,
            setting: None,
            line: None,
            number: None,
            value: self.value(),
            allowed,
            control,
            format: self.format(),
            measured: None,
            prompt: None,
            shown: Visibility::Always,
            locked: None,
            above: self.above(),
        })
    }

    /// Where the field's value comes from when the clip leaves it out; None where it then plays its default.
    fn above<'a>(self) -> Option<InheritedValue<ClipSlot, ClipContext<'a>>> {
        let (source, value): (InheritedFrom, fn(&ClipSlot, &ClipContext<'a>) -> PlainValue) =
            match self {
                ClipField::Name => (InheritedFrom::Pattern, first_pattern),
                ClipField::Direction => (InheritedFrom::Pattern, pattern_direction),
                ClipField::FollowAction => (InheritedFrom::Set, default_follow_action),
                ClipField::Scale => (InheritedFrom::Scene, scale_above),
                _ => return None,
            };
        Some(InheritedValue { source, value })
    }
}

fn pattern_orders(_clip: &ClipSlot, _around: &ClipContext<'_>) -> Vec<ShownChoice> {
    described_choices(
        ClipField::PatternOrder.described(),
        ChoiceNaming::Named(shown_name_of::<PatternOrder>),
    )
}

fn directions(_clip: &ClipSlot, _around: &ClipContext<'_>) -> Vec<ShownChoice> {
    described_choices(ClipField::Direction.described(), ChoiceNaming::Words)
}

fn morph_styles(_clip: &ClipSlot, _around: &ClipContext<'_>) -> Vec<ShownChoice> {
    described_choices(ClipField::MorphStyle.described(), ChoiceNaming::AsWritten)
}

fn follow_actions(_clip: &ClipSlot, _around: &ClipContext<'_>) -> Vec<ShownChoice> {
    described_choices(
        ClipField::FollowAction.described(),
        ChoiceNaming::Named(shown_name_of::<FollowAction>),
    )
}

/// The patterns of the set of the same kind as the clip's first pattern that the clip does not play, in the set's
/// order.
fn morph_targets(clip: &ClipSlot, around: &ClipContext<'_>) -> Vec<ShownChoice> {
    let own = clip.pattern_names();
    let first = own.first().and_then(|name| around.set.pattern(name));
    let kind = first.map_or(TrackKind::Normal, |pattern| pattern.kind());
    let mut names = Vec::new();
    for (name, _) in around.set.items(SetSectionWords::PATTERNS) {
        let is_kind = around.set.pattern(name).is_some_and(|pattern| pattern.kind() == kind);
        if is_kind && !own.contains(name) {
            names.push(name.clone());
        }
    }
    plain_choices(&names)
}

fn scales(_clip: &ClipSlot, around: &ClipContext<'_>) -> Vec<ShownChoice> {
    let scales = around.set.items(SetSectionWords::SCALES);
    plain_choices(&scales.iter().map(|(name, _)| name.clone()).collect::<Vec<String>>())
}

/// The song's tracks but the clip's own, in the song's order.
fn other_tracks(_clip: &ClipSlot, around: &ClipContext<'_>) -> Vec<ShownChoice> {
    let others: Vec<String> = around
        .song
        .track_names()
        .into_iter()
        .filter(|name| *name != around.track)
        .map(str::to_string)
        .collect();
    plain_choices(&others)
}

fn first_pattern(clip: &ClipSlot, _around: &ClipContext<'_>) -> PlainValue {
    let first = clip.pattern_names().into_iter().next();
    PlainValue::Text(first.unwrap_or_default())
}

/// The first pattern's direction, forward where it names none.
fn pattern_direction(clip: &ClipSlot, around: &ClipContext<'_>) -> PlainValue {
    let first = clip.pattern_names().into_iter().next().unwrap_or_default();
    let pattern = around.set.pattern(&first);
    PlainValue::Text(
        pattern.map_or(DIRECTION.default_value(), |pattern| pattern.get(&DIRECTION)).into(),
    )
}

fn default_follow_action(_clip: &ClipSlot, around: &ClipContext<'_>) -> PlainValue {
    PlainValue::Text(around.set.default_follow_action())
}

/// The scene's scale, else the song's, else no scale.
fn scale_above(_clip: &ClipSlot, around: &ClipContext<'_>) -> PlainValue {
    let scene = around.song.scenes().get(around.scene);
    let scale =
        scene.and_then(|scene| scene.own(&scene::SCALE)).or_else(|| around.song.scale_name());
    PlainValue::Text(scale.unwrap_or_else(|| messages::MSG_NO_SCALE.to_string()))
}
