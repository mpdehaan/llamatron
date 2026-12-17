// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's fades: the fade in and fade out of its scene and of each pattern it plays, placed along the clip, and the
//! gain they come to at each moment.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_math::Rational;
use llamatron_model::objects::choices::fade_apply::FadeApply;
use llamatron_model::objects::choices::ramp::RampSettings;
use llamatron_model::objects::pattern::{self, Pattern};
use llamatron_synthesis::dsp::{decibel_gain, DECIBELS_A_DECADE};

use crate::units::UNCHANGED_PERCENT;

/// How far apart, in whole notes, the gain is worked out along a fade: a 128th note, short enough that the sound
/// engine's smoothing joins the steps into one even curve.
const GAIN_STEP: (i128, i128) = (1, 128);
/// The quietest level a fade passes through, in decibels; a fade reaching 0% stops to silence from there.
const QUIETEST_DECIBELS: f64 = -60.0;
/// The gain of a clip no fade turns down.
const FULL_GAIN: f64 = 1.0;

/// One fade placed on a clip, in whole notes from the clip's start: when it begins and how long it takes, the percents
/// of full gain it goes from and to, and until when its end level lasts; outside that the clip plays at full gain.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipFade {
    pub begins: Rational,
    pub span: Rational,
    pub start: Rational,
    pub end: Rational,
    pub lasts_until: Rational,
}

impl ClipFade {
    /// The gain the fade sets at a moment: its curve, even in decibels from its start to its end percent, down to no
    /// quieter than QUIETEST_DECIBELS, a 0% end silent; its end level until it lasts no longer; full outside.
    fn gain_at(&self, time: Rational) -> f64 {
        if time < self.begins || time >= self.lasts_until {
            return FULL_GAIN;
        }
        let progress = ((time - self.begins) / self.span).to_float().min(1.0);
        let silent_at_start = progress == 0.0 && self.start == Rational::ZERO;
        let silent_at_end = progress == 1.0 && self.end == Rational::ZERO;
        if silent_at_start || silent_at_end {
            return 0.0;
        }
        let (from, to) = (decibels(self.start), decibels(self.end));
        decibel_gain(from + (to - from) * progress)
    }
}

/// A percent of full gain in decibels, no quieter than QUIETEST_DECIBELS.
fn decibels(percent: Rational) -> f64 {
    let gain = percent.to_float() / UNCHANGED_PERCENT as f64;
    if gain <= 0.0 {
        return QUIETEST_DECIBELS;
    }
    (DECIBELS_A_DECADE * gain.log10()).max(QUIETEST_DECIBELS)
}

/// The gain a clip's fades come to at a moment, in whole notes from its start: each fade's gain multiplied together, so
/// that a scene's fade at 50% and a pattern's at 50% give 25%.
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

/// One time a pattern plays in a clip: its name and where.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PatternPlay {
    pub(crate) name: String,
    pub(crate) place: ClipSpan,
}

/// A fade as an object sets it: the percents it goes from and to, an end left unset at full gain, and its length in
/// whole notes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FadeParts {
    start: Rational,
    end: Rational,
    over: Rational,
}

impl FadeParts {
    /// A scene's or a pattern's fade through its declaration, its length in whole notes at a bar's length, or None where
    /// it has no length or neither end.
    fn of<O: HasSettings>(
        object: &O,
        declared: &RampSettings<WholeKind>,
        bar: Rational,
    ) -> Option<FadeParts> {
        let over = object.own(&declared.over)?;
        let percent = |value: Option<i64>| value.map(|value| Rational::whole(i128::from(value)));
        let start = percent(object.own(&declared.start));
        let end = percent(object.own(&declared.end));
        if start.is_none() && end.is_none() {
            return None;
        }
        let full = Rational::whole(UNCHANGED_PERCENT);
        Some(FadeParts {
            start: start.unwrap_or(full),
            end: end.unwrap_or(full),
            over: declared.over.kind().to_whole_notes(over, bar),
        })
    }
}

/// A fade in and a fade out, each where one is set.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FadePair {
    fade_in: Option<FadeParts>,
    fade_out: Option<FadeParts>,
}

impl FadePair {
    /// An object's fade in and fade out through their declarations, their lengths in whole notes at a bar's length.
    pub(crate) fn of<O: HasSettings>(
        object: &O,
        fade_in: &RampSettings<WholeKind>,
        fade_out: &RampSettings<WholeKind>,
        bar: Rational,
    ) -> FadePair {
        FadePair {
            fade_in: FadeParts::of(object, fade_in, bar),
            fade_out: FadeParts::of(object, fade_out, bar),
        }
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

/// A pattern's fade in and fade out, each with whether it plays once in a clip or each time the pattern plays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PatternFades {
    fades: FadePair,
    in_apply: FadeApply,
    out_apply: FadeApply,
}

impl PatternFades {
    /// A pattern's fades through their declarations, their lengths in whole notes at a bar's length.
    pub(crate) fn of(pattern: &Pattern, bar: Rational) -> PatternFades {
        PatternFades {
            fades: FadePair::of(pattern, &pattern::FADE_IN, &pattern::FADE_OUT, bar),
            in_apply: pattern.get(&pattern::FADE_IN_APPLY),
            out_apply: pattern.get(&pattern::FADE_OUT_APPLY),
        }
    }
}

/// The fades of the patterns a clip plays, in the order they play: each pattern's fade in over the first time it plays
/// in the clip and its fade out ending with the last time, or each over every time it plays where it applies each time.
/// A pattern the set does not have fades nothing.
pub(crate) fn pattern_fades(
    plays: &[PatternPlay],
    fades_of: impl Fn(&str) -> Option<PatternFades>,
) -> Vec<ClipFade> {
    let mut fades = Vec::new();
    for (place, play) in plays.iter().enumerate() {
        let Some(declared) = fades_of(&play.name) else {
            continue;
        };
        let is_named = |other: &PatternPlay| other.name == play.name;
        let first = plays.iter().position(is_named);
        let last = plays.iter().rposition(is_named);
        let applied = |apply: FadeApply, once_at: Option<usize>| {
            apply == FadeApply::EachTime || once_at == Some(place)
        };
        let pair = FadePair {
            fade_in: declared.fades.fade_in.filter(|_| applied(declared.in_apply, first)),
            fade_out: declared.fades.fade_out.filter(|_| applied(declared.out_apply, last)),
        };
        fades.extend(pair.across(play.place, play.place.end));
    }
    fades
}

#[cfg(test)]
mod tests;
