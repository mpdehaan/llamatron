// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A value that glides toward where it is set, a sample at a time, so that a setting moved while a sound plays moves
//! the sound without a click or a zipper; and a part's setting that glides from where an edit found it to the edit's
//! value, read by each voice at its own sample through its instrument's glide.

use std::ops::Range;

use crate::dsp::MOST_FRAMES;

/// How near its target a gliding value counts as there, where it stops gliding.
const ARRIVED: f64 = 1e-9;
/// How long a setting moved while a sound plays takes to glide to its new place, in seconds.
pub(crate) const GLIDE_SECONDS: f64 = 0.01;

/// A value gliding toward its target along a one-pole curve.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Smoother {
    value: f64,
    target: f64,
    /// What the distance left is multiplied by each sample.
    keeps: f64,
}

impl Smoother {
    /// A value standing at a place, which glides to a new target in about a time, in seconds, at a sample rate.
    pub(crate) fn at(value: f64, seconds: f64, rate: f64) -> Smoother {
        Smoother { value, target: value, keeps: (-1.0 / (seconds * rate)).exp() }
    }

    /// Where it now stands.
    #[inline]
    pub(crate) fn value(&self) -> f64 {
        self.value
    }

    /// Where it glides to.
    pub(crate) fn target(&self) -> f64 {
        self.target
    }

    /// Glide to a new place.
    pub(crate) fn set_target(&mut self, target: f64) {
        self.target = target;
    }

    /// Whether it is still on its way.
    #[inline]
    pub(crate) fn is_moving(&self) -> bool {
        self.value != self.target
    }

    /// One sample's glide.
    #[inline]
    pub(crate) fn advance(&mut self) {
        let left = self.target - self.value;
        if left.abs() < ARRIVED {
            self.value = self.target;
            return;
        }
        self.value = self.target - left * self.keeps;
    }

    /// One sample's glide, and where it then stands.
    #[inline]
    pub(crate) fn next_value(&mut self) -> f64 {
        self.advance();
        self.value
    }

    /// Stand where another one stands, keeping its own target, so that it glides on from there.
    pub(crate) fn carry(&mut self, from: &Smoother) {
        self.value = from.value;
    }
}

/// How many smoothers a two-pole smoother runs through in a row, each for its share of the glide's time.
const TWO_POLE_STAGES: f64 = 2.0;

/// A value gliding toward its target through two of the shared smoothers in a row, each taking half the time, so that
/// it leaves where it stood with no corner, which a level moved straight after a held sine would make heard.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct TwoPoleSmoother {
    first: Smoother,
    second: Smoother,
}

impl TwoPoleSmoother {
    /// A value standing at a place, which glides to a new target in about a time, in seconds, at a sample rate.
    pub(crate) fn at(value: f64, seconds: f64, rate: f64) -> TwoPoleSmoother {
        let stage = Smoother::at(value, seconds / TWO_POLE_STAGES, rate);
        TwoPoleSmoother { first: stage, second: stage }
    }

    /// Where it now stands.
    #[inline]
    pub(crate) fn value(&self) -> f64 {
        self.second.value()
    }

    /// Glide to a new place.
    pub(crate) fn set_target(&mut self, target: f64) {
        self.first.set_target(target);
    }

    /// Stand at a place at once, still gliding to its target from there.
    pub(crate) fn stand_at(&mut self, value: f64) {
        self.first.value = value;
        self.second.value = value;
    }

    /// Whether it is still on its way.
    #[inline]
    pub(crate) fn is_moving(&self) -> bool {
        self.first.is_moving() || self.second.is_moving()
    }

    /// One sample's glide, and where it then stands.
    #[inline]
    pub(crate) fn next_value(&mut self) -> f64 {
        self.second.set_target(self.first.next_value());
        self.second.next_value()
    }

    /// Stand where another one stands, and move as it moves, keeping its own target, so that it glides on from there.
    pub(crate) fn carry(&mut self, from: &TwoPoleSmoother) {
        self.first.carry(&from.first);
        self.second.carry(&from.second);
    }
}

/// How much of an edit's move is still to go, a sample at a time: all of it as the edit is taken, gliding to none in
/// the shared glide's time with no corner. A part an edit moves reads it where a value would jump, to blend from where
/// the old one stood (a delay's read point, a gain) to its own.
#[derive(Clone, Copy, Debug)]
pub(crate) struct EditShare {
    left: TwoPoleSmoother,
}

impl EditShare {
    /// No edit's move left, at a sample rate.
    pub(crate) fn settled(rate: f64) -> EditShare {
        EditShare { left: TwoPoleSmoother::at(SETTLED, GLIDE_SECONDS, rate) }
    }

    /// Start again as an edit is taken: all of its move still to go.
    pub(crate) fn start(&mut self) {
        self.left.stand_at(ALL_LEFT);
    }

    /// How much is still to go after the last sample.
    #[inline]
    pub(crate) fn left(&self) -> f64 {
        self.left.value()
    }

    /// Whether some of an edit's move is still to go.
    #[inline]
    pub(crate) fn is_moving(&self) -> bool {
        self.left.is_moving()
    }

    /// One sample's glide, and how much is then still to go.
    #[inline]
    pub(crate) fn next_left(&mut self) -> f64 {
        self.left.next_value()
    }
}

/// No edit's move left: what a value reads where no edit glides it.
pub const SETTLED: f64 = 0.0;
/// All of an edit's move still to go: what a value reads as the edit is taken.
pub(crate) const ALL_LEFT: f64 = 1.0;

/// How much of an edit's move the values it moved have still to go, a sample at a time through the chunk, as an edit
/// share works it out. An instrument has one, which every part it plays reads.
pub struct EditGlide {
    share: EditShare,
    now: Vec<f64>,
}

impl EditGlide {
    /// A glide with no edit's move left, at a sample rate.
    pub fn settled(rate: f64) -> EditGlide {
        EditGlide { share: EditShare::settled(rate), now: vec![SETTLED; MOST_FRAMES] }
    }

    /// Start again as an edit is taken: all of its move still to go.
    pub fn start(&mut self) {
        self.share.start();
    }

    /// How much is still to go after the last sample worked out.
    pub fn left(&self) -> f64 {
        self.share.left()
    }

    /// Work out a part of the chunk, its places from where the last part ended.
    pub fn advance(&mut self, part: Range<usize>) {
        let part = part.start.min(MOST_FRAMES)..part.end.min(MOST_FRAMES);
        for left in &mut self.now[part] {
            *left = self.share.next_left();
        }
    }

    /// How much is still to go at a sample of the chunk now playing.
    #[inline]
    pub fn at(&self, sample: usize) -> f64 {
        self.now.get(sample).copied().unwrap_or(SETTLED)
    }
}

/// A part's setting as its sound reads it, gliding from where an edit found it to its own value as the instrument's
/// edit glide runs out; one no edit has moved reads as it is set, whatever is left.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GlidingValue {
    target: f64,
    from: f64,
}

impl GlidingValue {
    /// A setting's value, standing there.
    pub(crate) fn new(value: f64) -> GlidingValue {
        GlidingValue { target: value, from: value }
    }

    /// Where it stands with an edit's move left as given.
    #[inline]
    pub(crate) fn value(self, left: f64) -> f64 {
        self.target + (self.from - self.target) * left
    }

    /// Where it glides from: where the value an edit replaced stood, or its own where no edit moved it.
    pub(crate) fn from(self) -> f64 {
        self.from
    }

    /// Whether it is none, and glides from none.
    pub(crate) fn is_zero(self) -> bool {
        self.target == 0.0 && self.from == 0.0
    }

    /// Glide from where the value an edit replaces stood, with as much of its own edit's move left.
    pub(crate) fn glide_from(&mut self, old: GlidingValue, left: f64) {
        self.from = old.value(left);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::RATE;

    /// A value an edit moves glides from where the old one stood to its own as the instrument's edit glide runs out,
    /// leaving with no corner (its first step smaller than its second, where a single smoother's is the largest) and
    /// about two thirds of the way
    /// there by the glide's time; a value no edit moved reads as it is set throughout.
    #[test]
    fn an_edited_value_glides_from_the_old_one_and_an_unmoved_one_stands() {
        let (old, new, moved_by_none) = (0.0, 1.0, 0.5);
        let mut edits = EditGlide::settled(RATE);
        let mut value = GlidingValue::new(new);
        value.glide_from(GlidingValue::new(old), edits.left());
        edits.start();
        let time = (GLIDE_SECONDS * RATE) as usize;
        edits.advance(0..time);
        let at = |sample: usize| value.value(edits.at(sample));
        let (first, second) = (at(0) - old, at(1) - at(0));
        assert!(first < second, "{first} then {second}");
        let near = 0.1;
        let one_time_constant = 1.0 - (-1.0f64).exp();
        assert!((at(time - 1) - one_time_constant).abs() < near, "{}", at(time - 1));
        let unmoved = GlidingValue::new(moved_by_none);
        assert!((0..time).all(|sample| unmoved.value(edits.at(sample)) == moved_by_none));
    }

    /// A smoother glides to its target, nearly two thirds of the way in its time and all the way after a few times,
    /// never past it, and it stands still once there.
    #[test]
    fn a_smoother_glides_to_its_target_and_stops() {
        let seconds = 0.01;
        let target = 1.0;
        let mut smoother = Smoother::at(0.0, seconds, RATE);
        smoother.set_target(target);
        let time = (seconds * RATE) as usize;
        let mut last = 0.0;
        for _ in 0..time {
            smoother.advance();
            assert!(smoother.value() >= last && smoother.value() <= target);
            last = smoother.value();
        }
        let one_time_constant = 1.0 - (-1.0f64).exp();
        let near = 0.01;
        assert!((smoother.value() - one_time_constant).abs() < near, "{}", smoother.value());
        let settled = 30;
        for _ in 0..time * settled {
            smoother.advance();
        }
        assert_eq!(smoother.value(), target);
        assert!(!smoother.is_moving());
    }
}
