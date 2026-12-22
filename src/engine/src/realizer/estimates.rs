// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a song comes to without playing it: each written-out scene's length and seconds, a pass of a clip's patterns,
//! and the refusal of a scene that could not play.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;
use llamatron_model::constants::problem_keys;
use llamatron_model::file::constants::file_format::ClipSlotWords;
use llamatron_model::objects::clip::{self, ClipSlot};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::scene::Scene;
use llamatron_strings::marks::MSG_CIRCLE_ARROW;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

use crate::error::{refused, Rendered};
use crate::realizer::tempo::tempo_in;
use crate::realizer::{SceneRepeat, SongRealizer};
use crate::row_clock::RowClock;
use crate::units::WHOLE_NOTE_SECONDS_AT_ONE;

/// The tracks of a scene whose grabs go round in a circle, back to where they start, or None: a clip grabbing from a track
/// follows that track's grab, and a grab from a track with nothing in the scene grabs nothing.
fn grab_circle(scene: &Scene) -> Option<Vec<TrackId>> {
    for start in scene.track_ids() {
        let mut path = vec![start];
        loop {
            let last = path.last().copied().unwrap_or_default();
            let following = scene.clip_slot(last).and_then(|clip| clip.own(&clip::GRAB_TRACK));
            let Some(following) = following else { break };
            if scene.clip_slot(following).is_none() || path[1..].contains(&following) {
                break;
            }
            if following == start {
                path.push(start);
                return Some(path);
            }
            path.push(following);
        }
    }
    None
}

impl<'a> SongRealizer<'a> {
    /// How long one pass through a clip's patterns lasts, in whole notes.
    pub fn pass_length(&self, clip_slot: &ClipSlot) -> Rendered<Rational> {
        let mut one_pass = Rational::ZERO;
        for name in clip_slot.get(&clip::PATTERNS) {
            let pattern = self.setlist.pattern(&name).ok_or_else(|| {
                refused(errors::ERR_CLIP_SLOT_NO_SUCH_PATTERN, &[(fill::NAME, &name)])
            })?;
            one_pass = one_pass + self.setlist.pattern_length(pattern);
        }
        Ok(one_pass)
    }

    /// How long a clip lasts played once: its patterns repeat times, whether or not it loops.
    pub(super) fn played_once(
        &self,
        scene: &SceneRepeat<'_>,
        track: TrackId,
    ) -> Rendered<Rational> {
        let Some(clip_slot) = scene.scene.clip_slot(track) else {
            return Ok(Rational::ZERO);
        };
        let one_pass = self.pass_length(clip_slot)?;
        Ok(Rational::whole(clip_slot.get(&clip::REPEAT) as i128) * one_pass)
    }

    /// Refuse a scene whose playing would fail without playing it: a pattern with scale degrees where neither its clip, nor
    /// the scene, nor the song has a scale, or grabs that go round in a circle.
    fn check_plays(&self, scene: &SceneRepeat<'a>) -> Rendered<()> {
        for track in scene.scene.track_ids() {
            let Some(clip) = scene.scene.clip_slot(track) else {
                continue;
            };
            let mut names = clip.get(&clip::PATTERNS);
            names.extend(clip.own(&clip::MORPH_TO));
            let has_scale = clip.own(&clip::SCALE).is_some() || scene.scale_name.is_some();
            for name in names {
                let Some(pattern) = self.setlist.pattern(&name) else {
                    continue;
                };
                if !has_scale && !pattern.is_drum() && pattern.has_note_steps() {
                    let place =
                        named(errors::ERR_WHERE_PATTERN, &[(fill::NAME, name.as_str().into())]);
                    return Err(refused(
                        errors::ERR_NO_SCALE,
                        &[(problem_keys::WHERE, &place), (problem_keys::SCENE, &scene.describe())],
                    ));
                }
            }
        }
        if let Some(circle) = grab_circle(scene.scene) {
            let names: Vec<String> =
                circle.into_iter().map(|track| self.song.track_name(track)).collect();
            let looped = names.join(MSG_CIRCLE_ARROW);
            return Err(refused(
                errors::ERR_CIRCULAR_GRAB,
                &[(problem_keys::SCENE, &scene.describe()), (ClipSlotWords::LOOP, &looped)],
            ));
        }
        Ok(())
    }

    /// How many seconds each written-out scene lasts, worked out without playing, timed beat by beat where it ramps;
    /// none for a scene that could not play.
    pub fn written_scene_seconds(&self) -> Vec<Option<f64>> {
        self.scenes.iter().map(|scene| self.seconds_of(scene).ok()).collect()
    }

    /// How many seconds a written-out scene lasts at its tempo, through its row's clock where it ramps, exactly where it
    /// keeps one tempo; refused where it could not play.
    fn seconds_of(&self, scene: &SceneRepeat<'a>) -> Rendered<f64> {
        let length = self.scene_length(scene)?;
        self.check_plays(scene)?;
        Ok(match self.tempos_of(scene)? {
            Some(tempos) => RowClock::new(&tempos).seconds_at_exact(length),
            None => {
                let whole = Rational::whole(WHOLE_NOTE_SECONDS_AT_ONE);
                (length * whole / tempo_in(scene.scene, self.song)).to_float()
            }
        })
    }

    /// How long a scene lasts: its longest clip that does not loop, worked out without playing.
    pub(crate) fn scene_length(&self, scene: &SceneRepeat<'a>) -> Rendered<Rational> {
        if let Some(length) = self.clip_cache.lengths.get(&scene.number) {
            return Ok(length);
        }
        if self.is_decided_by_playing(scene) {
            // A statement can cut one of its clips short, so its length is found by playing it, with its draws.
            self.draw_timeline(scene)?;
            return self
                .clip_cache
                .lengths
                .get(&scene.number)
                .ok_or_else(|| Self::cannot_be_played(scene));
        }
        if scene.scene.every_clip_loops() {
            if !self.looping_scenes_go_round {
                return Err(refused(
                    errors::ERR_RENDERER_EVERY_CLIP_LOOPS,
                    &[(problem_keys::SCENE, &scene.describe())],
                ));
            }
            let mut length = Rational::ZERO;
            for track in scene.scene.track_ids() {
                length = length.max(self.played_once(scene, track)?);
            }
            self.clip_cache.lengths.put(scene.number, length);
            return Ok(length);
        }
        let mut length = Rational::ZERO;
        for (_, clip_slot) in scene.scene.clip_slots() {
            if !clip_slot.get(&clip::LOOP) {
                let one_pass = self.pass_length(clip_slot)?;
                length =
                    length.max(Rational::whole(clip_slot.get(&clip::REPEAT) as i128) * one_pass);
            }
        }
        self.clip_cache.lengths.put(scene.number, length);
        Ok(length)
    }
}
