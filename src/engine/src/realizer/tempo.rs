// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tempo a scene plays at: its own or the song's, and the ramps into and out of it across its whole play.

use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::scene::Scene;
use llamatron_model::objects::song::Song;
use llamatron_model::schema::tables::limits::{MAX_TEMPO, MIN_TEMPO};

use crate::error::Rendered;
use crate::realizer::{SongRealizer, WrittenScene};
use crate::units::{percent_of, DEFAULT_TEMPO};

/// A tempo or a percentage read as an exact number.
pub(super) fn exact(value: &Data) -> Option<Rational> {
    llamatron_model::schema::validation::number(value).ok()
}

/// The tempo a scene plays at where it changes the song's: the song's scaled by the scene's percentage.
pub(super) fn own_tempo(scene: &Scene, song: &Song) -> Option<Rational> {
    scaled_tempo(exact(&song.tempo())?, scene.tempo_percent()?)
}

/// A tempo scaled by a percentage, held to the tempos a set may hold.
fn scaled_tempo(tempo: Rational, percent: Rational) -> Option<Rational> {
    let scaled = percent_of(tempo, percent);
    Some(
        scaled
            .max(Rational::whole(MIN_TEMPO as i128))
            .min(Rational::whole(MAX_TEMPO as i128)),
    )
}

/// The tempo a scene plays at: the song's, scaled by its own percentage where it has one.
pub fn tempo_in(scene: &Scene, song: &Song) -> Rational {
    own_tempo(scene, song)
        .or_else(|| exact(&song.tempo()))
        .unwrap_or(Rational::whole(DEFAULT_TEMPO))
}

/// A number rounded to some decimal places, as Python's round(number, places) rounds a float.
fn rounded(value: f64, places: usize) -> f64 {
    format!("{value:.places$}").parse().unwrap_or(value)
}

/// A scene's tempo ramp one way, its ends tempos or None where blank and its bars, or None where it changes nothing.
#[derive(Clone, Copy)]
struct TempoRamp {
    start: Option<f64>,
    end: Option<f64>,
    over: Rational,
}

/// Whether either of a scene's tempo ramps changes its tempo.
pub fn ramps_tempo(scene: &Scene, song: &Song) -> bool {
    let base = tempo_in(scene, song);
    [WrittenRamp::coming_in(scene), WrittenRamp::going_out(scene)]
        .into_iter()
        .any(|written| tempo_ramp(&written, base).is_some())
}

/// A scene's tempo ramp one way as the scene holds it: its ends as percentages of the song's tempo, and its bars.
struct WrittenRamp {
    start: Option<Rational>,
    end: Option<Rational>,
    over: Option<i64>,
}

impl WrittenRamp {
    fn coming_in(scene: &Scene) -> WrittenRamp {
        WrittenRamp {
            start: scene.tempo_in_start(),
            end: scene.tempo_in_end(),
            over: scene.tempo_in_over(),
        }
    }

    fn going_out(scene: &Scene) -> WrittenRamp {
        WrittenRamp {
            start: scene.tempo_out_start(),
            end: scene.tempo_out_end(),
            over: scene.tempo_out_over(),
        }
    }
}

fn tempo_ramp(written: &WrittenRamp, base: Rational) -> Option<TempoRamp> {
    let over = written.over?;
    let (start, end) = (written.start, written.end);
    if start.is_none() && end.is_none() {
        return None;
    }
    Some(TempoRamp {
        start: start
            .and_then(|start| scaled_tempo(base, start))
            .map(|tempo| tempo.to_float()),
        end: end
            .and_then(|end| scaled_tempo(base, end))
            .map(|tempo| tempo.to_float()),
        over: Rational::whole(i128::from(over)),
    })
}

/// The tempo between a ramp's ends a share of the way along, a blank end being the tempo there would have been.
fn between(ramp: &TempoRamp, base: f64, share: Rational) -> f64 {
    let start = ramp.start.unwrap_or(base);
    let end = ramp.end.unwrap_or(base);
    rounded(start + (end - start) * share.to_float(), TEMPO_PLACES)
}

/// A scene's tempo across its whole play: its tempo, the ramps into and out of it, how long the play lasts, the
/// song's bar, and the step the tempo changes by.
struct RampedPlay {
    base: Rational,
    ramp_in: Option<TempoRamp>,
    ramp_out: Option<TempoRamp>,
    length: Rational,
    bar: Rational,
    step: Rational,
}

impl RampedPlay {
    /// The play's tempos, step by step, each change of tempo with when it starts.
    fn tempos(&self) -> Vec<(Rational, f64)> {
        let (length, step) = (self.length, self.step);
        let base_float = self.base.to_float();
        let span = |ramp: &Option<TempoRamp>| match ramp {
            Some(ramp) => ramp.over * self.bar,
            None => length,
        };
        let in_span = span(&self.ramp_in);
        let out_span = span(&self.ramp_out);
        let out_from = length - out_span;
        let mut tempos: Vec<(Rational, f64)> = Vec::new();
        let mut time = Rational::ZERO;
        while time < length || tempos.is_empty() {
            let tempo = match (&self.ramp_in, &self.ramp_out) {
                (Some(ramp), _) if time < in_span => between(ramp, base_float, time / in_span),
                (_, Some(ramp)) if time >= out_from => between(
                    ramp,
                    base_float,
                    ((time - out_from + step) / out_span).min(Rational::whole(1)),
                ),
                _ => base_float,
            };
            if tempos.last().is_none_or(|(_, last)| *last != tempo) {
                tempos.push((time, tempo));
            }
            time = time + step;
        }
        tempos
    }
}

/// The decimal places a ramped tempo is rounded to.
const TEMPO_PLACES: usize = 4;

impl<'a> SongRealizer<'a> {
    /// The song's tempo, or the tempo a song with none plays at.
    pub(super) fn song_tempo(&self) -> Rational {
        exact(&self.song.tempo()).unwrap_or(Rational::whole(DEFAULT_TEMPO))
    }

    /// The tempo a written-out scene plays at: its own, or the song's where it sets none.
    pub(crate) fn scene_tempo(&self, scene: &WrittenScene<'_>) -> Rational {
        scene.tempo.unwrap_or_else(|| self.song_tempo())
    }

    /// A written-out scene's tempos where its scene ramps its tempo, the first at its start, or None for one tempo: a scene's
    /// ramps count bars across its whole play, every repeat together, so each repeat takes the part of them inside it.
    pub(super) fn tempos_of(
        &self,
        scene: &WrittenScene<'a>,
    ) -> Rendered<Option<Vec<(Rational, f64)>>> {
        let played = scene.scene;
        let base = tempo_in(played, self.song);
        let (ramp_in, ramp_out) = (
            tempo_ramp(&WrittenRamp::coming_in(played), base),
            tempo_ramp(&WrittenRamp::going_out(played), base),
        );
        if ramp_in.is_none() && ramp_out.is_none() {
            return Ok(None);
        }
        let mut start = Rational::ZERO;
        let mut here = (Rational::ZERO, Rational::ZERO);
        let mut length = Rational::ZERO;
        for written in self
            .scenes
            .iter()
            .filter(|written| std::ptr::eq(written.scene, played))
        {
            let own = self.scene_length(written)?;
            if written.number == scene.number {
                here = (start, start + own);
            }
            start = start + own;
            length = length + own;
        }
        let bar = self.time_signature.bar_length();
        let play = RampedPlay {
            base,
            ramp_in,
            ramp_out,
            length,
            bar,
            step: self.setlist.step_size(),
        };
        let tempos = play.tempos();
        let (start, end) = here;
        let before = tempos
            .iter()
            .rfind(|(time, _)| *time <= start)
            .map(|(_, tempo)| *tempo)
            .unwrap_or(DEFAULT_TEMPO as f64);
        let mut within = vec![(Rational::ZERO, before)];
        within.extend(
            tempos
                .iter()
                .filter(|(time, _)| start < *time && *time < end)
                .map(|(time, tempo)| (*time - start, *tempo)),
        );
        Ok(Some(within))
    }
}
