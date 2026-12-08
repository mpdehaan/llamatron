// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The clip's description as its page shows it: each setting's row, with its label, its value, the values it allows
//! and where its value comes from when the clip leaves it out, worked out where the clip stands.

use std::ops::RangeInclusive;

use llamatron_description::above::{Above, Source};
use llamatron_description::allowed::{Allowed, Choice};
use llamatron_description::control::Control;
use llamatron_description::plain::Plain;
use llamatron_description::row::Row;
use llamatron_description::shown::Shown;
use llamatron_names::file_format::{Direction, Section};
use llamatron_names::pairs::lookup;
use llamatron_strings::spoken::as_words;
use llamatron_strings::{labels, messages};

use super::{ClipField, ClipSlot};
use crate::objects::setlist::Setlist;
use crate::objects::song::Song;
use crate::objects::track_kind::TrackKind;
use crate::schema::tables::settings::{self as tables, Described};

/// Where a clip stands: its set, its song, its scene's place in the song and its track.
pub struct ClipSurroundings<'a> {
    pub set: &'a Setlist,
    pub song: &'a Song,
    pub scene: usize,
    pub track: &'a str,
}

/// How a choice of the file's words shows on the page.
#[derive(Clone, Copy)]
enum Names {
    AsWritten,
    Words,
    Table(&'static [(&'static str, &'static str)]),
}

impl Names {
    fn shown(self, word: &str) -> String {
        match self {
            Names::AsWritten => word.to_string(),
            Names::Words => as_words(word),
            Names::Table(table) => {
                lookup(table, &word).map_or(word.to_string(), |name| name.to_string())
            }
        }
    }
}

impl ClipField {
    /// The field's row on the clip's page; None for a field its page draws in a tab of its own, its loudness, its
    /// shapes, its patterns, its chains and the draws it starts again.
    pub fn row<'a>(self) -> Option<Row<ClipSlot, ClipSurroundings<'a>>> {
        let (label, allowed, control) = match self {
            ClipField::Name => (labels::MSG_NAME_LABEL, Allowed::Text, Control::Typed),
            ClipField::PatternOrder => (
                labels::MSG_PATTERN_ORDER_LABEL,
                Allowed::OneOf(pattern_orders),
                Control::Chosen,
            ),
            ClipField::Direction => (
                labels::MSG_DIRECTION_LABEL,
                Allowed::OneOf(directions),
                Control::Chosen,
            ),
            ClipField::Repeat => (
                labels::MSG_REPEAT_LABEL,
                Allowed::Range(repeats),
                Control::Stepped,
            ),
            ClipField::Loop => (labels::MSG_LOOP_LABEL, Allowed::YesOrNo, Control::Toggle),
            ClipField::MorphTo => (
                labels::MSG_MORPH_TO_LABEL,
                Allowed::OneOf(morph_targets),
                Control::Chosen,
            ),
            ClipField::MorphStyle => (
                labels::MSG_MORPH_DIRECTION_LABEL,
                Allowed::OneOf(morph_styles),
                Control::Chosen,
            ),
            ClipField::FollowAction => (
                labels::MSG_FOLLOW_ACTION_LABEL,
                Allowed::OneOf(follow_actions),
                Control::Chosen,
            ),
            ClipField::Scale => (
                labels::MSG_SCALE_LABEL,
                Allowed::OneOf(scales),
                Control::Chosen,
            ),
            ClipField::GrabTrack => (
                labels::MSG_GRAB_TRACK_LABEL,
                Allowed::OneOf(other_tracks),
                Control::Chosen,
            ),
            _ => return None,
        };
        Some(Row {
            label,
            value: self.value(),
            allowed,
            control,
            shown: Shown::Always,
            above: self.above(),
        })
    }

    /// Where the field's value comes from when the clip leaves it out; None where it then plays its default.
    fn above<'a>(self) -> Option<Above<ClipSlot, ClipSurroundings<'a>>> {
        let (source, value): (Source, fn(&ClipSlot, &ClipSurroundings<'a>) -> Plain) = match self {
            ClipField::Name => (Source::Pattern, first_pattern),
            ClipField::Direction => (Source::Pattern, pattern_direction),
            ClipField::FollowAction => (Source::Set, default_follow_action),
            ClipField::Scale => (Source::Scene, scale_above),
            _ => return None,
        };
        Some(Above { source, value })
    }

    /// The file's words the schema allows for the field, in the schema's order.
    fn written_choices(self) -> Vec<&'static str> {
        let Described::Choice { choices, .. } = self.described() else {
            return Vec::new();
        };
        let words = choices.iter().filter_map(|choice| match choice {
            tables::Plain::Text(word) => Some(*word),
            _ => None,
        });
        words.collect()
    }

    /// The field's choices of the file's words, each shown by its name.
    fn named_choices(self, names: Names) -> Vec<Choice> {
        let words = self.written_choices();
        words.iter().map(|word| choice_of(word, names)).collect()
    }
}

/// One choice of a word, shown by its name.
fn choice_of(word: &str, names: Names) -> Choice {
    Choice {
        value: Plain::Text(word.to_string()),
        shown: names.shown(word),
    }
}

/// Choices of names shown as they are written.
fn plain_choices(names: &[String]) -> Vec<Choice> {
    names
        .iter()
        .map(|name| choice_of(name, Names::AsWritten))
        .collect()
}

fn pattern_orders(_clip: &ClipSlot, _around: &ClipSurroundings<'_>) -> Vec<Choice> {
    ClipField::PatternOrder.named_choices(Names::Table(labels::MSG_PATTERN_ORDER_NAMES))
}

fn directions(_clip: &ClipSlot, _around: &ClipSurroundings<'_>) -> Vec<Choice> {
    ClipField::Direction.named_choices(Names::Words)
}

fn morph_styles(_clip: &ClipSlot, _around: &ClipSurroundings<'_>) -> Vec<Choice> {
    ClipField::MorphStyle.named_choices(Names::AsWritten)
}

fn follow_actions(_clip: &ClipSlot, _around: &ClipSurroundings<'_>) -> Vec<Choice> {
    ClipField::FollowAction.named_choices(Names::Table(labels::MSG_FOLLOW_ACTION_NAMES))
}

fn repeats(_clip: &ClipSlot, _around: &ClipSurroundings<'_>) -> RangeInclusive<i64> {
    match ClipField::Repeat.described() {
        Described::WholeNumber {
            lowest, highest, ..
        } => lowest.unwrap_or(i64::MIN)..=highest.unwrap_or(i64::MAX),
        _ => i64::MIN..=i64::MAX,
    }
}

/// The patterns of the set of the same kind as the clip's first pattern that the clip does not play, in the set's
/// order.
fn morph_targets(clip: &ClipSlot, around: &ClipSurroundings<'_>) -> Vec<Choice> {
    let own = clip.pattern_names();
    let first = own.first().and_then(|name| around.set.pattern(name));
    let kind = first.map_or(TrackKind::Normal, |pattern| pattern.kind());
    let mut names = Vec::new();
    for (name, _) in around.set.items(Section::PATTERNS) {
        let is_kind = around
            .set
            .pattern(name)
            .is_some_and(|pattern| pattern.kind() == kind);
        if is_kind && !own.contains(name) {
            names.push(name.clone());
        }
    }
    plain_choices(&names)
}

fn scales(_clip: &ClipSlot, around: &ClipSurroundings<'_>) -> Vec<Choice> {
    let scales = around.set.items(Section::SCALES);
    plain_choices(
        &scales
            .iter()
            .map(|(name, _)| name.clone())
            .collect::<Vec<String>>(),
    )
}

/// The song's tracks but the clip's own, in the song's order.
fn other_tracks(_clip: &ClipSlot, around: &ClipSurroundings<'_>) -> Vec<Choice> {
    let others: Vec<String> = around
        .song
        .track_names()
        .into_iter()
        .filter(|name| *name != around.track)
        .map(str::to_string)
        .collect();
    plain_choices(&others)
}

fn first_pattern(clip: &ClipSlot, _around: &ClipSurroundings<'_>) -> Plain {
    let first = clip.pattern_names().into_iter().next();
    Plain::Text(first.unwrap_or_default())
}

/// The first pattern's direction, forward where it names none.
fn pattern_direction(clip: &ClipSlot, around: &ClipSurroundings<'_>) -> Plain {
    let first = clip.pattern_names().into_iter().next().unwrap_or_default();
    let direction = around
        .set
        .pattern(&first)
        .and_then(|pattern| pattern.direction());
    Plain::Text(direction.unwrap_or_else(|| Direction::FORWARD.to_string()))
}

fn default_follow_action(_clip: &ClipSlot, around: &ClipSurroundings<'_>) -> Plain {
    Plain::Text(around.set.default_follow_action())
}

/// The scene's scale, else the song's, else no scale.
fn scale_above(_clip: &ClipSlot, around: &ClipSurroundings<'_>) -> Plain {
    let scene = around.song.scenes().get(around.scene);
    let scale = scene
        .and_then(|scene| scene.scale_name())
        .or_else(|| around.song.scale_name());
    Plain::Text(scale.unwrap_or_else(|| messages::MSG_NO_SCALE.to_string()))
}
