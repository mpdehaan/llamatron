// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tempo a scene plays at: its own or the song's, and the ramps into and out of it across its whole play.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::constants::units::PAIR;
use llamatron_math::Rational;
use llamatron_model::kinds::length::LengthKind;
use llamatron_model::objects::scene::{self, Scene};
use llamatron_model::objects::setlist;
use llamatron_model::objects::song::settings::{MAX_TEMPO, MIN_TEMPO};
use llamatron_model::objects::song::{self, Song};

use crate::error::Rendered;
use crate::positions::latest_started;
use crate::realizer::{SceneRepeat, SongRealizer};

/// The tempo a scene plays at where it changes the song's: the song's scaled by the scene's percentage.
pub(super) fn own_tempo(scene: &Scene, song: &Song) -> Option<Rational> {
    Some(scaled_tempo(song.get(&song::TEMPO), scene.own(&scene::TEMPO)?))
}

/// A tempo scaled by a percentage, limited to the tempos a set may have.
fn scaled_tempo(tempo: Rational, percent: Rational) -> Rational {
    let scaled = tempo.percent_of(percent);
    scaled.max(Rational::whole(MIN_TEMPO as i128)).min(Rational::whole(MAX_TEMPO as i128))
}

/// The tempo a scene plays at: the song's, scaled by its own percentage where it has one.
pub fn tempo_in(scene: &Scene, song: &Song) -> Rational {
    own_tempo(scene, song).unwrap_or_else(|| song.get(&song::TEMPO))
}

/// A number rounded to some decimal places, as Python's round(number, places) rounds a float.
fn rounded(value: f64, places: usize) -> f64 {
    Rational::parse(&format!("{value:.places$}")).map_or(value, |rounded| rounded.to_float())
}

/// A scene's tempo ramp one way: the tempos it goes from and to, and its length in its kind's unit.
#[derive(Clone, Copy)]
struct TempoRamp {
    start: f64,
    end: f64,
    over: Rational,
    over_kind: LengthKind,
}

/// Whether either of a scene's tempo ramps changes its tempo.
pub fn ramps_tempo(scene: &Scene, song: &Song) -> bool {
    tempo_ramps(scene, tempo_in(scene, song)).iter().any(Option::is_some)
}

/// A scene's tempo ramps in and out, their levels percentages of the tempo it plays at, each None where it has no level or
/// no length.
fn tempo_ramps(scene: &Scene, base: Rational) -> [Option<TempoRamp>; PAIR] {
    [&scene::TEMPO_IN, &scene::TEMPO_OUT].map(|declared| {
        let over = scene.own(&declared.over)?;
        let ramped = scaled_tempo(base, scene.own(&declared.level)?);
        let (start, end) = declared.side.ends(ramped.to_float(), base.to_float());
        Some(TempoRamp { start, end, over, over_kind: *declared.over.kind() })
    })
}

/// The tempo between a ramp's ends a share of the way along.
fn between(ramp: &TempoRamp, share: Rational) -> f64 {
    rounded(ramp.start + (ramp.end - ramp.start) * share.to_float(), TEMPO_PLACES)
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
            Some(ramp) => ramp.over_kind.to_whole_notes(ramp.over, self.bar),
            None => length,
        };
        let in_span = span(&self.ramp_in);
        let out_span = span(&self.ramp_out);
        let out_from = length - out_span;
        let mut tempos: Vec<(Rational, f64)> = Vec::new();
        let mut time = Rational::ZERO;
        while time < length || tempos.is_empty() {
            let tempo = match (&self.ramp_in, &self.ramp_out) {
                (Some(ramp), _) if time < in_span => between(ramp, time / in_span),
                (_, Some(ramp)) if time >= out_from => {
                    let share = (time - out_from + step) / out_span;
                    between(ramp, share.min(Rational::whole(1)))
                }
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
        self.song.get(&song::TEMPO)
    }

    /// The tempo a written-out scene plays at: its own, or the song's where it sets none.
    pub(crate) fn scene_tempo(&self, scene: &SceneRepeat<'_>) -> Rational {
        scene.tempo.unwrap_or_else(|| self.song_tempo())
    }

    /// A written-out scene's tempos where its scene ramps its tempo, the first at its start, or None for one tempo: a scene's
    /// ramps count bars across its whole play, every repeat together, so each repeat takes the part of them inside it.
    pub(super) fn tempos_of(
        &self,
        scene: &SceneRepeat<'a>,
    ) -> Rendered<Option<Vec<(Rational, f64)>>> {
        let played = scene.scene;
        let base = tempo_in(played, self.song);
        let [ramp_in, ramp_out] = tempo_ramps(played, base);
        if ramp_in.is_none() && ramp_out.is_none() {
            return Ok(None);
        }
        let mut start = Rational::ZERO;
        let mut here = (Rational::ZERO, Rational::ZERO);
        let mut length = Rational::ZERO;
        for written in self.scenes.iter().filter(|written| std::ptr::eq(written.scene, played)) {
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
            step: self.setlist.get(&setlist::STEP_SIZE),
        };
        let tempos = play.tempos();
        let (start, end) = here;
        let before = latest_started(&tempos, start)
            .copied()
            .unwrap_or_else(|| song::TEMPO.default_value().to_float());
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
