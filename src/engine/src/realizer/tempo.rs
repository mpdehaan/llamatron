// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tempo a scene plays at: its own or the song's, and the ramps into and out of it across its whole play.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::constants::units::PAIR;
use llamatron_math::Rational;
use llamatron_model::kinds::length::LengthKind;
use llamatron_model::objects::choices::placed_ramps::{PlacedRamp, PlacedRamps};
use llamatron_model::objects::scene::{self, Scene};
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

/// A scene's tempo ramps in and out, their levels percentages of the tempo it plays at, each None where it has no
/// level, and both while their switch is off.
fn tempo_ramps(scene: &Scene, base: Rational) -> [Option<TempoRamp>; PAIR] {
    scene::TEMPO_FADE.switched_on(scene).map(|declared| {
        let declared = declared?;
        let ramped = scaled_tempo(base, scene.own(&declared.level)?);
        let over = scene.get(&declared.over);
        let (start, end) = declared.side.ends(ramped.to_float(), base.to_float());
        Some(TempoRamp { start, end, over, over_kind: *declared.over.kind() })
    })
}

/// How often a ramp changes the tempo, in whole notes.
const RAMP_STEP: Rational = Rational::from_lowest_terms(1, 16);

/// A scene's tempo across its whole play: its tempo, the ramps into and out of it, how long the play lasts and the
/// song's bar.
struct RampedPlay {
    base: Rational,
    ramp_in: Option<TempoRamp>,
    ramp_out: Option<TempoRamp>,
    length: Rational,
    bar: Rational,
}

impl RampedPlay {
    /// The ramps placed over the play. The ramp out's last tempo lasts past the play's end, so that the play's last step
    /// can play the tempo at the step's own end.
    fn placed_ramps(&self) -> PlacedRamps<f64> {
        let placed = |ramp: TempoRamp, begins: Rational, lasts_after: Rational| {
            let ends = begins + self.span(&ramp);
            let (from, to) = (ramp.start, ramp.end);
            PlacedRamp { begins, ends, from, to, lasts_until: ends + lasts_after }
        };
        let ramp_in = self.ramp_in.map(|ramp| placed(ramp, Rational::ZERO, Rational::ZERO));
        let ramp_out = self
            .ramp_out
            .map(|ramp| placed(ramp, self.length - self.span(&ramp), Rational::whole(1)));
        PlacedRamps::new(ramp_in, ramp_out, self.base.to_float())
    }

    /// How long a ramp takes, in whole notes.
    fn span(&self, ramp: &TempoRamp) -> Rational {
        ramp.over_kind.to_whole_notes(ramp.over, self.bar)
    }

    /// The tempo of the step that starts at a time: a ramp in's at the step's start, so that the play starts at the ramp's
    /// first tempo, and a ramp out's at the step's end, so that it ends at the ramp's last.
    fn tempo_at(&self, ramps: &PlacedRamps<f64>, time: Rational) -> f64 {
        let of_in = ramps.ramp_in().and_then(|ramp| ramp.level_at(time));
        let has_begun = |ramp: &&PlacedRamp<f64>| time >= ramp.begins;
        let of_out = ramps.ramp_out().filter(has_begun);
        let of_out = of_out.and_then(|ramp| ramp.level_at(time + RAMP_STEP));
        let ramped = ramps.further_level(of_in, of_out);
        ramped.map_or_else(|| self.base.to_float(), |tempo| rounded(tempo, TEMPO_PLACES))
    }

    /// The play's tempos, step by step, each change of tempo with when it starts.
    fn tempos(&self) -> Vec<(Rational, f64)> {
        let ramps = self.placed_ramps();
        let mut tempos: Vec<(Rational, f64)> = Vec::new();
        let mut time = Rational::ZERO;
        while time < self.length || tempos.is_empty() {
            let tempo = self.tempo_at(&ramps, time);
            if tempos.last().is_none_or(|(_, last)| *last != tempo) {
                tempos.push((time, tempo));
            }
            time = time + RAMP_STEP;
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
        let play = RampedPlay { base, ramp_in, ramp_out, length, bar };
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
