// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a song comes to without playing it: each written-out scene's length and seconds, the song's seconds, and
//! the refusal of a scene that could not play.

use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::song::Scene;
use llamatron_model::schema::tables::file_format::ClipSlotSetting;
use llamatron_names::{fill, problem_keys};
use llamatron_strings::marks::MSG_CIRCLE_ARROW;
use llamatron_strings::{errors, named};

use crate::error::{refused, RenderError, Rendered};
use crate::realizer::tempo::tempo_in;
use crate::realizer::{SongRealizer, WrittenScene};
use crate::units::WHOLE_NOTE_SECONDS_AT_ONE;

/// What a written-out scene lasts by the estimate: its seconds and each clip's, by track, or the problem that stops it.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneEstimate {
    pub seconds: Option<f64>,
    pub clips: Vec<(String, f64)>,
    pub problem: Option<String>,
}

/// How many seconds into a row of tempos a time in whole notes falls.
fn row_seconds_at(tempos: &[(Rational, f64)], time: Rational) -> f64 {
    let whole = |tempo: f64| WHOLE_NOTE_SECONDS_AT_ONE as f64 / tempo;
    let mut starts = Vec::new();
    let mut seconds = Vec::new();
    let mut at = 0.0;
    for (place, (start, _)) in tempos.iter().enumerate() {
        let start = start.to_float();
        if place > 0 {
            at += (start - starts[place - 1]) * whole(tempos[place - 1].1);
        }
        starts.push(start);
        seconds.push(at);
    }
    let time = time.to_float();
    if starts.len() == 1 {
        return time * whole(tempos[0].1);
    }
    let place = starts.iter().rposition(|start| *start <= time).unwrap_or(0);
    seconds[place] + (time - starts[place]) * whole(tempos[place].1)
}

/// The tracks of a scene whose grabs go round in a circle, back to where they start, or None: a clip grabbing from a track
/// follows that track's grab, and a grab from a track with nothing in the scene grabs nothing.
fn grab_circle(scene: &Scene) -> Option<Vec<String>> {
    for start in scene.track_names() {
        let mut path = vec![start.to_string()];
        loop {
            let last = path.last().cloned().unwrap_or_default();
            let following = scene
                .get_clip_slot(&last)
                .and_then(|clip| clip.get_written(ClipSlotSetting::GRAB_TRACK))
                .and_then(Data::as_str)
                .map(str::to_string);
            let Some(following) = following else { break };
            if scene.get_clip_slot(&following).is_none() || path[1..].contains(&following) {
                break;
            }
            if following == start {
                path.push(start.to_string());
                return Some(path);
            }
            path.push(following);
        }
    }
    None
}

impl<'a> SongRealizer<'a> {
    /// How long one pass through a clip's patterns lasts.
    fn one_pass_length(
        &self,
        clip_slot: &llamatron_model::objects::song::ClipSlot,
    ) -> Rendered<Rational> {
        let mut one_pass = Rational::ZERO;
        for name in clip_slot.get_pattern_names() {
            let pattern = self.setlist.get_pattern(&name).ok_or_else(|| {
                refused(
                    errors::ERR_CLIP_SLOT_NO_SUCH_PATTERN,
                    &[(fill::NAME, &name)],
                )
            })?;
            one_pass = one_pass + self.setlist.pattern_length(pattern);
        }
        Ok(one_pass)
    }

    /// How long a clip lasts played once: its patterns repeat times, whether or not it loops.
    pub(super) fn played_once(&self, scene: &WrittenScene<'_>, track: &str) -> Rendered<Rational> {
        let Some(clip_slot) = scene.scene.get_clip_slot(track) else {
            return Ok(Rational::ZERO);
        };
        let one_pass = self.one_pass_length(clip_slot)?;
        Ok(Rational::whole(clip_slot.get_repeat() as i128) * one_pass)
    }

    /// How long a track's clip lasts in a written-out scene, in whole notes, without playing: as long as its scene where it
    /// loops, as long as it played where the draws can cut it short, and otherwise its patterns repeat times.
    pub fn clip_length(&self, scene: &WrittenScene<'a>, track: &str) -> Rendered<Rational> {
        let Some(clip_slot) = scene.scene.get_clip_slot(track) else {
            return Ok(Rational::ZERO);
        };
        if self.cuts_passes(scene, track) && !self.fills_its_scene(scene, track) {
            self.scene_length(scene)?;
            if let Some(length) = self.draw_cache.decided_length(scene.number, track) {
                return Ok(length);
            }
        }
        if clip_slot.loops() {
            return self.scene_length(scene);
        }
        self.played_once(scene, track)
    }

    /// Refuse a scene whose playing would fail without playing it: a pattern with scale degrees where neither its clip, nor
    /// the scene, nor the song has a scale, or grabs that go round in a circle.
    fn check_plays(&self, scene: &WrittenScene<'a>) -> Rendered<()> {
        for track in scene.scene.track_names() {
            let Some(clip) = scene.scene.get_clip_slot(track) else {
                continue;
            };
            let mut names = clip.get_pattern_names();
            if let Some(target) = clip
                .get_written(ClipSlotSetting::MORPH_TO)
                .and_then(Data::as_str)
            {
                names.push(target.to_string());
            }
            let has_scale = clip.get_scale_name().is_some() || scene.scale_name.is_some();
            for name in names {
                let Some(pattern) = self.setlist.get_pattern(&name) else {
                    continue;
                };
                if !has_scale && !pattern.is_drum() && pattern.has_note_steps() {
                    let place = named(
                        errors::ERR_WHERE_PATTERN,
                        &[(fill::NAME, name.as_str().into())],
                    );
                    return Err(refused(
                        errors::ERR_NO_SCALE,
                        &[
                            (problem_keys::WHERE, &place),
                            (problem_keys::SCENE, &scene.number),
                        ],
                    ));
                }
            }
        }
        if let Some(circle) = grab_circle(scene.scene) {
            let looped = circle.join(MSG_CIRCLE_ARROW);
            return Err(refused(
                errors::ERR_CIRCULAR_GRAB,
                &[
                    (problem_keys::SCENE, &scene.describe()),
                    (ClipSlotSetting::LOOP, &looped),
                ],
            ));
        }
        Ok(())
    }

    /// Each written-out scene's estimate, as the frozen answers give it: how long it lasts and each of its clips, in
    /// seconds, or its problem, worked out without playing.
    pub fn estimate(&self) -> Vec<SceneEstimate> {
        let mut estimates = Vec::new();
        for scene in &self.scenes {
            let tempos = self.tempos_of(scene);
            let whole =
                Rational::whole(WHOLE_NOTE_SECONDS_AT_ONE) / tempo_in(scene.scene, self.song);
            let seconds_of = |length: Rational, tempos: &Option<Vec<(Rational, f64)>>| match tempos
            {
                Some(tempos) => row_seconds_at(tempos, length),
                None => (length * whole).to_float(),
            };
            let worked_out = self.scene_length(scene).and_then(|length| {
                self.check_plays(scene)?;
                let tempos = tempos.clone()?;
                let mut clips = Vec::new();
                for track in scene.scene.track_names() {
                    clips.push((
                        track.to_string(),
                        seconds_of(self.clip_length(scene, track)?, &tempos),
                    ));
                }
                Ok((seconds_of(length, &tempos), clips))
            });
            estimates.push(match worked_out {
                Ok((seconds, clips)) => SceneEstimate {
                    seconds: Some(seconds),
                    clips,
                    problem: None,
                },
                Err(RenderError::Refused(problem)) => SceneEstimate {
                    seconds: None,
                    clips: Vec::new(),
                    problem: Some(problem),
                },
            });
        }
        estimates
    }

    /// How long the song lasts in seconds, every written-out scene's length at its tempo, timed beat by beat where it ramps,
    /// or None where any scene's length can't be worked out, summed over its plays.
    pub fn song_seconds(&self) -> Option<f64> {
        let mut exact = Rational::ZERO;
        let mut float: Option<f64> = None;
        for scene in &self.scenes {
            let length = self.scene_length(scene).ok()?;
            match self.tempos_of(scene).ok()? {
                Some(tempos) => {
                    let seconds = row_seconds_at(&tempos, length);
                    float = Some(float.unwrap_or_else(|| exact.to_float()) + seconds);
                }
                None => {
                    let whole = Rational::whole(WHOLE_NOTE_SECONDS_AT_ONE)
                        / tempo_in(scene.scene, self.song);
                    match float.as_mut() {
                        Some(sum) => *sum += (length * whole).to_float(),
                        None => exact = exact + length * whole,
                    }
                }
            }
        }
        Some(float.unwrap_or_else(|| exact.to_float()))
    }

    /// How long a scene lasts: its longest clip that does not loop, worked out without playing.
    pub fn scene_length(&self, scene: &WrittenScene<'a>) -> Rendered<Rational> {
        if let Some(length) = self.clip_cache.length(scene.number) {
            return Ok(length);
        }
        if self.is_settled_by_playing(scene) {
            // A statement can cut one of its clips short, so its length is found by playing it, with its draws.
            self.draw_timeline(scene)?;
            return self
                .clip_cache
                .length(scene.number)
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
            for track in scene.scene.track_names() {
                length = length.max(self.played_once(scene, track)?);
            }
            self.clip_cache.cache_length(scene.number, length);
            return Ok(length);
        }
        let mut length = Rational::ZERO;
        for (_, clip_slot) in scene.scene.clip_slots() {
            if !clip_slot.loops() {
                let one_pass = self.one_pass_length(clip_slot)?;
                length = length.max(Rational::whole(clip_slot.get_repeat() as i128) * one_pass);
            }
        }
        self.clip_cache.cache_length(scene.number, length);
        Ok(length)
    }
}
