// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scene's launch across the written-out scenes, every repeat of it in a row: where it starts, how far into it a repeat
//! is, how long it lasts, and the clips a track played in it before a repeat.

use std::rc::Rc;

use llamatron_math::Rational;
use llamatron_model::objects::ids::TrackId;

use crate::clip::Clip;
use crate::error::Rendered;
use crate::realizer::{SceneRepeat, SongRealizer};

impl<'a> SongRealizer<'a> {
    /// The place among the written-out scenes of the first play of a scene.
    fn launch_start(&self, scene: &SceneRepeat<'_>) -> usize {
        let mut place = (scene.number - 1) as usize;
        while place > 0 && !self.scenes[place].first_play {
            place -= 1;
        }
        place
    }

    /// The plays of a scene before this one since the scene was launched, in order: none on its first play.
    fn plays_since_launch(&self, scene: &SceneRepeat<'_>) -> &[SceneRepeat<'a>] {
        &self.scenes[self.launch_start(scene)..(scene.number - 1) as usize]
    }

    /// How long some written-out scenes last together.
    fn length_of(&self, scenes: &[SceneRepeat<'a>]) -> Rendered<Rational> {
        let mut length = Rational::ZERO;
        for written in scenes {
            length = length + self.scene_length(written)?;
        }
        Ok(length)
    }

    /// How long the plays of a scene before this one lasted since the scene was launched.
    pub(crate) fn time_since_launch(&self, scene: &SceneRepeat<'_>) -> Rendered<Rational> {
        self.length_of(self.plays_since_launch(scene))
    }

    /// The clips a track played in the plays of a scene before this one since the scene was launched, in order.
    pub(crate) fn clips_since_launch(
        &self,
        scene: &SceneRepeat<'a>,
        track: TrackId,
    ) -> Rendered<Vec<Rc<Clip>>> {
        let earlier = self.plays_since_launch(scene);
        let clips = earlier.iter().map(|written| self.realized_clip(written, track));
        Ok(clips.collect::<Rendered<Vec<_>>>()?.into_iter().flatten().collect())
    }

    /// How long every play of a scene in a row lasts.
    pub(crate) fn launch_length(&self, scene: &SceneRepeat<'_>) -> Rendered<Rational> {
        let start = self.launch_start(scene);
        let repeats = self.scenes[start + 1..].iter().take_while(|written| !written.first_play);
        self.length_of(&self.scenes[start..=start + repeats.count()])
    }
}
