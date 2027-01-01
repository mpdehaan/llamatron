// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's fades of its volume and of its velocity: the fade in and fade out of its scene and its own, placed along the
//! clip, and the gain that the volume's come to at each moment.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_math::Rational;
use llamatron_model::objects::choices::placed_ramps::{PlacedRamp, PlacedRamps, RampLevel};
use llamatron_model::objects::choices::ramp::{RampPair, RampSettings};
use llamatron_synthesis::dsp::{decibel_gain, QUIETEST_FADE_DECIBELS};

use crate::units::UNCHANGED_PERCENT;

/// How far apart, in whole notes, the gain is worked out along a fade: a 128th note, short enough that the sound
/// engine's smoothing joins the steps into one even curve.
const GAIN_STEP: (i128, i128) = (1, 128);
/// The gain of a clip no fade turns down.
const FULL_GAIN: f64 = 1.0;

/// The gain of a fade's level in decibels, silent at the quietest, which only a level of 0% is at.
fn fade_gain(decibels: f64) -> f64 {
    if decibels <= QUIETEST_FADE_DECIBELS {
        return 0.0;
    }
    decibel_gain(decibels)
}

/// The gain a clip's fades come to at a moment, in whole notes from its start: that of each object's fades multiplied
/// together, so that a scene's fade at 50% and the clip's own at 50% give 25%.
pub fn gain_at(fades: &[PlacedRamps<f64>], time: Rational) -> f64 {
    fades.iter().map(|fade| fade.level_at(time).map_or(FULL_GAIN, fade_gain)).product()
}

/// Each change of a clip's gain while it plays, in whole notes from its start: its gain at its start, then the gain a
/// GAIN_STEP apart along each fade, where each fade reaches its end and where its end level stops lasting, a gain
/// equal to the one before left out.
pub fn gain_changes(fades: &[PlacedRamps<f64>], length: Rational) -> Vec<(Rational, f64)> {
    let step = Rational::new(GAIN_STEP.0, GAIN_STEP.1);
    let mut times = vec![Rational::ZERO];
    for fade in fades.iter().flat_map(PlacedRamps::ramps) {
        let mut time = fade.begins;
        while time < fade.ends {
            times.push(time);
            time = time + step;
        }
        times.extend([fade.ends, fade.lasts_until]);
    }
    times.retain(|time| *time >= Rational::ZERO && *time < length);
    times.sort();
    times.dedup();
    let mut changes: Vec<(Rational, f64)> = Vec::new();
    for time in times {
        let gain = gain_at(fades, time);
        if changes.last().is_none_or(|(_, before)| *before != gain) {
            changes.push((time, gain));
        }
    }
    changes
}

/// Where something plays on a clip: its start and end, in whole notes from the clip's start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ClipSpan {
    pub(crate) start: Rational,
    pub(crate) end: Rational,
}

/// A fade as an object sets it: the percents it goes from and to, one of them full gain, and its length in whole notes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FadeParts {
    start: Rational,
    end: Rational,
    over: Rational,
}

impl FadeParts {
    /// A scene's or a clip's fade through its declaration, its length in whole notes at a bar's length, or None where it
    /// has no level.
    fn of<O: HasSettings>(
        object: &O,
        declared: &RampSettings<WholeKind>,
        bar: Rational,
    ) -> Option<FadeParts> {
        let level = Rational::whole(i128::from(object.own(&declared.level)?));
        let over = object.get(&declared.over);
        let (start, end) = declared.side.ends(level, Rational::whole(UNCHANGED_PERCENT));
        Some(FadeParts { start, end, over: declared.over.kind().to_whole_notes(over, bar) })
    }
}

/// A fade in and a fade out, each where one is set.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FadePair {
    fade_in: Option<FadeParts>,
    fade_out: Option<FadeParts>,
}

impl FadePair {
    /// An object's fade in and fade out through their declaration, their lengths in whole notes at a bar's length;
    /// neither while their switch is off.
    pub(crate) fn of<O: HasSettings>(
        object: &O,
        declared: &RampPair<WholeKind>,
        bar: Rational,
    ) -> FadePair {
        let [fade_in, fade_out] =
            declared.switched_on(object).map(|ramp| FadeParts::of(object, ramp?, bar));
        FadePair { fade_in, fade_out }
    }

    /// The pair placed across a play: the fade in from the play's start, its end level lasting no further; the fade
    /// out ending where the play ends, its end level lasting until a time. A percent becomes a level in the measure that
    /// the fade is straight in.
    pub(crate) fn across<L: RampLevel>(
        &self,
        play: ClipSpan,
        lasts_until: Rational,
        to_level: fn(Rational) -> L,
    ) -> PlacedRamps<L> {
        let placed = |parts: FadeParts, begins: Rational, lasts_until: Rational| PlacedRamp {
            begins,
            ends: begins + parts.over,
            from: to_level(parts.start),
            to: to_level(parts.end),
            lasts_until,
        };
        let fade_in = self.fade_in.map(|parts| placed(parts, play.start, play.start + parts.over));
        let fade_out = self.fade_out.map(|parts| placed(parts, play.end - parts.over, lasts_until));
        PlacedRamps::new(fade_in, fade_out, to_level(Rational::whole(UNCHANGED_PERCENT)))
    }
}

#[cfg(test)]
mod tests;
