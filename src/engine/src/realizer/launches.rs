// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scene's launch across the written-out scenes, every repeat of it in a row: where it starts, how far into it a repeat
//! is, how long it lasts, the clips a track played in it before a repeat, and how far these came in their step orders,
//! which a later round of a looping scene goes on from.

use std::collections::HashMap;
use std::rc::Rc;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::pattern::STEP_ORDER;

use crate::clip::Clip;
use crate::error::Rendered;
use crate::order::{continues_past_a_pass, OrderPlaces};
use crate::realizer::{SceneRepeat, SongRealizer};

/// How far the patterns of each track of a scene are in their step orders as a later round of the scene starts.
pub(super) struct RoundStart {
    scene: usize,
    places: HashMap<TrackId, OrderPlaces>,
}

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

    /// How far a track's patterns are in their step orders as a play of a scene starts: where the plays before it since
    /// the scene was launched left them.
    pub(crate) fn order_places(
        &self,
        scene: &SceneRepeat<'a>,
        track: TrackId,
    ) -> Rendered<OrderPlaces> {
        let round = self.round_start.as_ref().filter(|round| round.scene == scene.index());
        let start = round.and_then(|round| round.places.get(&track)).cloned().unwrap_or_default();
        let earlier = self.clips_since_launch(scene, track)?;
        Ok(earlier.iter().fold(start, |places, clip| places.after(&clip.plays)))
    }

    /// The same render, a scene of the song played as a later round of it: the patterns of each of its tracks go on
    /// through their step orders from the places given.
    pub fn with_round_start(
        mut self,
        scene: usize,
        places: HashMap<TrackId, OrderPlaces>,
    ) -> SongRealizer<'a> {
        self.round_start = Some(RoundStart { scene, places });
        self
    }

    /// Whether each round of a scene can differ from the one before it: whether a pattern that one of its clips plays or
    /// morphs into has a step order that goes on past a pass.
    pub fn has_rounds_that_differ(&self, scene: usize) -> bool {
        let goes_on = |name: &String| {
            let pattern = self.setlist().pattern(name);
            pattern.is_some_and(|pattern| continues_past_a_pass(pattern.get(&STEP_ORDER)))
        };
        self.song().scene(scene).is_some_and(|scene| {
            scene.clip_slots().iter().any(|(_, clip)| clip.played_patterns().iter().any(goes_on))
        })
    }

    /// How long every play of a scene in a row lasts.
    pub(crate) fn launch_length(&self, scene: &SceneRepeat<'_>) -> Rendered<Rational> {
        let start = self.launch_start(scene);
        let repeats = self.scenes[start + 1..].iter().take_while(|written| !written.first_play);
        self.length_of(&self.scenes[start..=start + repeats.count()])
    }
}
