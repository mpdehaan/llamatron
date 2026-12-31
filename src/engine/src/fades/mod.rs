// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's fades of its volume and of its velocity: the fade in and fade out of its scene and its own, placed along the
//! clip, and the gain or the percentage of velocity that they come to at each moment.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_math::Rational;
use llamatron_model::objects::choices::ramp::{RampPair, RampSettings};
use llamatron_synthesis::dsp::{decibel_gain, fade_decibels};

use crate::units::UNCHANGED_PERCENT;

/// How far apart, in whole notes, the gain is worked out along a fade: a 128th note, short enough that the sound
/// engine's smoothing joins the steps into one even curve.
const GAIN_STEP: (i128, i128) = (1, 128);
/// The gain of a clip no fade turns down.
const FULL_GAIN: f64 = 1.0;

/// One fade placed on a clip, in whole notes from the clip's start: when it begins and how long it takes, the percents
/// of full level it goes from and to, and until when its end level lasts; outside that the clip plays at full level.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipFade {
    pub begins: Rational,
    pub span: Rational,
    pub start: Rational,
    pub end: Rational,
    pub lasts_until: Rational,
}

impl ClipFade {
    /// How far through the fade a moment is, from 0 to 1, and 1 until its end level lasts no longer; None outside it.
    fn progress_at(&self, time: Rational) -> Option<Rational> {
        let is_inside = time >= self.begins && time < self.lasts_until;
        is_inside.then(|| ((time - self.begins) / self.span).min(Rational::whole(1)))
    }

    /// The percent a velocity fade sets at a moment, moving evenly from its start to its end percent; None outside it.
    pub(crate) fn percent_at(&self, time: Rational) -> Option<Rational> {
        self.progress_at(time).map(|progress| self.start + (self.end - self.start) * progress)
    }

    /// The gain a volume fade sets at a moment: its curve, even in decibels from its start to its end percent, down to no
    /// quieter than QUIETEST_FADE_DECIBELS, a 0% end silent; its end level until it lasts no longer; full outside.
    fn gain_at(&self, time: Rational) -> f64 {
        let Some(progress) = self.progress_at(time).map(|progress| progress.to_float()) else {
            return FULL_GAIN;
        };
        let silent_at_start = progress == 0.0 && self.start == Rational::ZERO;
        let silent_at_end = progress == 1.0 && self.end == Rational::ZERO;
        if silent_at_start || silent_at_end {
            return 0.0;
        }
        let (from, to) = (fade_decibels(self.start), fade_decibels(self.end));
        decibel_gain(from + (to - from) * progress)
    }
}

/// The gain a clip's fades come to at a moment, in whole notes from its start: each fade's gain multiplied together, so
/// that a scene's fade at 50% and the clip's own at 50% give 25%.
pub fn gain_at(fades: &[ClipFade], time: Rational) -> f64 {
    fades.iter().map(|fade| fade.gain_at(time)).product()
}

/// Each change of a clip's gain while it plays, in whole notes from its start: its gain at its start, then the gain a
/// GAIN_STEP apart along each fade, where each fade reaches its end and where its end level stops lasting, a gain
/// equal to the one before left out.
pub fn gain_changes(fades: &[ClipFade], length: Rational) -> Vec<(Rational, f64)> {
    let step = Rational::new(GAIN_STEP.0, GAIN_STEP.1);
    let mut times = vec![Rational::ZERO];
    for fade in fades {
        let ends = fade.begins + fade.span;
        let mut time = fade.begins;
        while time < ends {
            times.push(time);
            time = time + step;
        }
        times.extend([ends, fade.lasts_until]);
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
    /// has no length or no level.
    fn of<O: HasSettings>(
        object: &O,
        declared: &RampSettings<WholeKind>,
        bar: Rational,
    ) -> Option<FadeParts> {
        let over = object.own(&declared.over)?;
        let level = Rational::whole(i128::from(object.own(&declared.level)?));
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
    /// out ending where the play ends, its end level lasting until a time.
    pub(crate) fn across(&self, play: ClipSpan, lasts_until: Rational) -> Vec<ClipFade> {
        let fade_in = self.fade_in.map(|parts| ClipFade {
            begins: play.start,
            span: parts.over,
            start: parts.start,
            end: parts.end,
            lasts_until: play.start + parts.over,
        });
        let fade_out = self.fade_out.map(|parts| ClipFade {
            begins: play.end - parts.over,
            span: parts.over,
            start: parts.start,
            end: parts.end,
            lasts_until,
        });
        fade_in.into_iter().chain(fade_out).collect()
    }
}

#[cfg(test)]
mod tests;
