// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A run across the written-out scenes: where a generator's starts, as its Restart says, how far into it a scene is,
//! how long it lasts, and the clips a track played in it since its scene was launched.

use std::rc::Rc;

use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::GeneratorRestart;
use llamatron_model::objects::ids::TrackId;

use crate::clip::Clip;
use crate::error::Rendered;
use crate::realizer::{SceneRepeat, SongRealizer};

impl<'a> SongRealizer<'a> {
    /// Where a written-out scene starts from the song's top: the scenes before it laid end to end.
    pub(super) fn scene_start(&self, scene: &SceneRepeat<'a>) -> Rendered<Rational> {
        let mut start = Rational::ZERO;
        for written in &self.scenes[..(scene.number - 1) as usize] {
            start = start + self.scene_length(written)?;
        }
        Ok(start)
    }

    /// The place among the written-out scenes that a generator's run starts at, as its Restart says: this scene, the first
    /// play of this scene, or the song's first.
    pub(super) fn run_start(
        &self,
        scene: &SceneRepeat<'_>,
        restart: Option<GeneratorRestart>,
    ) -> usize {
        let here = (scene.number - 1) as usize;
        match restart {
            Some(GeneratorRestart::WholeSong) => 0,
            Some(GeneratorRestart::OnNewScene) => {
                let mut place = here;
                while place > 0 && !self.scenes[place].first_play {
                    place -= 1;
                }
                place
            }
            Some(GeneratorRestart::EveryClip) | None => here,
        }
    }

    /// How far into its run a generator is as a written-out scene starts.
    pub(crate) fn run_offset(
        &self,
        scene: &SceneRepeat<'a>,
        restart: Option<GeneratorRestart>,
    ) -> Rendered<Rational> {
        let start = self.run_start(scene, restart);
        let mut offset = Rational::ZERO;
        for written in &self.scenes[start..(scene.number - 1) as usize] {
            offset = offset + self.scene_length(written)?;
        }
        Ok(offset)
    }

    /// The clips a track played in the plays of a scene before this one since the scene was launched, in order: its
    /// earlier repeats, none on its first play.
    pub(crate) fn clips_since_launch(
        &self,
        scene: &SceneRepeat<'a>,
        track: TrackId,
    ) -> Rendered<Vec<Rc<Clip>>> {
        let launched = self.run_start(scene, Some(GeneratorRestart::OnNewScene));
        let earlier = &self.scenes[launched..(scene.number - 1) as usize];
        let clips = earlier.iter().map(|written| self.realized_clip(written, track));
        Ok(clips.collect::<Rendered<Vec<_>>>()?.into_iter().flatten().collect())
    }

    /// How long a generator's whole run lasts: the clip, every play of the scene in a row, or the whole song.
    pub(crate) fn run_span(
        &self,
        scene: &SceneRepeat<'a>,
        restart: Option<GeneratorRestart>,
        clip_length: Rational,
    ) -> Rendered<Rational> {
        let Some(restart) = restart.filter(|restart| *restart != GeneratorRestart::EveryClip)
        else {
            return Ok(clip_length);
        };
        let start = self.run_start(scene, Some(restart));
        let mut end = start + 1;
        while end < self.scenes.len()
            && (restart == GeneratorRestart::WholeSong || !self.scenes[end].first_play)
        {
            end += 1;
        }
        let mut length = Rational::ZERO;
        for written in &self.scenes[start..end] {
            length = length + self.scene_length(written)?;
        }
        Ok(length)
    }
}
