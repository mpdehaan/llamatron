// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The scene's description as its page shows it: each setting's row, with its label, its value, the values it allows
//! and where its value comes from when the scene leaves it out, worked out where the scene stands.

use std::ops::RangeInclusive;

use llamatron_description::above::{Above, Source};
use llamatron_description::allowed::{Allowed, Choice};
use llamatron_description::control::Control;
use llamatron_description::plain::Plain;
use llamatron_description::row::Row;
use llamatron_description::shown::Shown;
use llamatron_names::file_format::Section;
use llamatron_strings::{labels, messages};

use super::{Scene, SceneField};
use crate::objects::row_choices::{described_choices, described_range, plain_choices, Names};
use crate::objects::setlist::Setlist;
use crate::objects::song::Song;

/// Where a scene stands: its set and its song.
pub struct SceneSurroundings<'a> {
    pub set: &'a Setlist,
    pub song: &'a Song,
}

impl SceneField {
    /// The field's row on the scene's page; None for a field its page draws in its own way, its groove, its tempo and
    /// its ramps, and its chains and the draws it starts again.
    pub fn row<'a>(self) -> Option<Row<Scene, SceneSurroundings<'a>>> {
        let (label, allowed, control) = match self {
            SceneField::Name => (labels::MSG_NAME_LABEL, Allowed::Text, Control::Typed),
            SceneField::Section => (
                labels::MSG_SCENE_SECTION_LABEL,
                Allowed::OneOf(sections),
                Control::Chosen,
            ),
            SceneField::Repeat => (
                labels::MSG_REPEAT_LABEL,
                Allowed::Range(repeats),
                Control::Stepped,
            ),
            SceneField::LaunchTogether => (
                labels::MSG_LAUNCH_TOGETHER_LABEL,
                Allowed::YesOrNo,
                Control::Toggle,
            ),
            SceneField::Scale => (
                labels::MSG_SCALE_LABEL,
                Allowed::OneOf(scales),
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

    /// Where the field's value comes from when the scene leaves it out; None where it then plays its default.
    fn above<'a>(self) -> Option<Above<Scene, SceneSurroundings<'a>>> {
        match self {
            SceneField::Scale => Some(Above {
                source: Source::Song,
                value: song_scale,
            }),
            _ => None,
        }
    }
}

fn sections(_scene: &Scene, _around: &SceneSurroundings<'_>) -> Vec<Choice> {
    described_choices(SceneField::Section.described(), Names::AsWritten)
}

fn repeats(_scene: &Scene, _around: &SceneSurroundings<'_>) -> RangeInclusive<i64> {
    described_range(SceneField::Repeat.described())
}

fn scales(_scene: &Scene, around: &SceneSurroundings<'_>) -> Vec<Choice> {
    let scales = around.set.items(Section::SCALES);
    let names: Vec<String> = scales.iter().map(|(name, _)| name.clone()).collect();
    plain_choices(&names)
}

/// The song's scale, else no scale.
fn song_scale(_scene: &Scene, around: &SceneSurroundings<'_>) -> Plain {
    let scale = around.song.scale_name();
    Plain::Text(scale.unwrap_or_else(|| messages::MSG_NO_SCALE.to_string()))
}
