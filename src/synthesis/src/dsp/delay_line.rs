// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A delay line read between its samples.

use crate::dsp::{cubic, flushed};

pub(crate) struct DelayLine {
    samples: Vec<f64>,
    mask: usize,
    latest: usize,
}

/// How many samples a reading weighs past the one it falls on.
const READ_AHEAD: usize = 4;

/// A read point an edit can move, a whole number of samples behind the line's latest: read where it stands, blended
/// from where the old one read as the edit's move runs out, so that the read head never jumps, and a delay moved far
/// fades across rather than sweeping the pitch over everything between.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ReadPoint {
    from: usize,
    to: usize,
}

/// How much of an edit's move may be left for a read point moved again to blend from where the old blend came from.
pub(crate) const MOSTLY_LEFT: f64 = 0.5;

impl ReadPoint {
    /// A read point standing a number of samples behind the latest.
    pub(crate) const fn new(delay: usize) -> ReadPoint {
        ReadPoint { from: delay, to: delay }
    }

    /// Blend from where the read point an edit replaces mostly read, with as much of that one's own move left.
    pub(crate) fn glide_from(&mut self, old: ReadPoint, left: f64) {
        self.from = if left > MOSTLY_LEFT { old.from } else { old.to };
    }

    /// The line read a number of samples further back than the point, with an edit's move left as given.
    #[inline]
    pub(crate) fn at(self, line: &DelayLine, further: usize, left: f64) -> f64 {
        self.blended(left, |delay| line.at(delay + further))
    }

    /// What a reading gives at the point, a number of samples behind the latest, with an edit's move left as given.
    #[inline]
    pub(crate) fn blended(self, left: f64, read: impl Fn(usize) -> f64) -> f64 {
        let own = read(self.to);
        if left == 0.0 || self.from == self.to {
            return own;
        }
        own + (read(self.from) - own) * left
    }
}

impl DelayLine {
    pub(crate) fn new(longest: usize) -> DelayLine {
        let length = (longest + READ_AHEAD).next_power_of_two();
        DelayLine { samples: vec![0.0; length], mask: length - 1, latest: 0 }
    }

    pub(crate) fn reset(&mut self) {
        self.samples.fill(0.0);
    }

    /// Go on from what the line an edit replaces holds, taking its samples over where it is at least as long, the other
    /// taking this one's, to be thrown away, so that a read the edit moves in can still blend from where the old one
    /// read; else copying all of its samples into this longer one, making nothing new.
    pub(crate) fn carry(&mut self, from: &mut DelayLine) {
        if self.samples.len() <= from.samples.len() {
            std::mem::swap(&mut self.samples, &mut from.samples);
            std::mem::swap(&mut self.mask, &mut from.mask);
            self.latest = from.latest;
            return;
        }
        for ago in 0..self.samples.len().min(from.samples.len()) {
            let place = (self.latest + self.samples.len() - ago) & self.mask;
            self.samples[place] = from.at(ago);
        }
    }

    /// Copy what another line, as long as this one, holds, making nothing new.
    pub(crate) fn copy(&mut self, from: &DelayLine) {
        self.samples.copy_from_slice(&from.samples);
        self.latest = from.latest;
    }

    #[inline]
    pub(crate) fn push(&mut self, sample: f64) {
        self.latest = (self.latest + 1) & self.mask;
        self.samples[self.latest] = flushed(sample);
    }

    /// The sample pushed a whole number of samples ago.
    #[inline]
    pub(crate) fn at(&self, delay: usize) -> f64 {
        self.samples[(self.latest + self.samples.len() - delay) & self.mask]
    }

    /// What was pushed a number of samples ago, at least one, by a cubic through the four samples around it.
    #[inline]
    pub(crate) fn read(&self, delay: f64) -> f64 {
        let delay = delay.max(1.0);
        let whole = delay as usize;
        let share = delay - whole as f64;
        cubic::between(std::array::from_fn(|place| self.at(whole - 1 + place)), share)
    }

    /// What was pushed a number of samples ago, at least three, by a seventh-order Lagrange polynomial through the
    /// eight samples around it: far truer than the cubic for high tones read at a moving delay (a 9 kHz tone at 48 kHz
    /// read 53 dB true against the cubic's 30), at about four times its cost. Each point's weight is the product of
    /// the read's distances to the other points, over its divisor, worked out by running products from either end.
    #[inline]
    pub(crate) fn read_fine(&self, delay: f64) -> f64 {
        let delay = delay.max(FINE_NEAREST);
        let whole = delay as usize;
        let share = delay - whole as f64;
        let distances: [f64; FINE_POINTS] =
            std::array::from_fn(|index| share + FINE_BEFORE as f64 - index as f64);
        let mut from_newer = [1.0; FINE_POINTS];
        for index in 1..FINE_POINTS {
            from_newer[index] = from_newer[index - 1] * distances[index - 1];
        }
        let mut from_older = 1.0;
        let mut sum = 0.0;
        for index in (0..FINE_POINTS).rev() {
            let weight = from_newer[index] * from_older * FINE_RECIPROCALS[index];
            sum += weight * self.at(whole + index - FINE_BEFORE);
            from_older *= distances[index];
        }
        sum
    }
}

/// The fine read's eight points: three newer than the sample it falls on, that one, and four older; the nearest delay
/// it reads; and one over each point's Lagrange divisor, the product of its distances to the others.
const FINE_POINTS: usize = 8;
const FINE_BEFORE: usize = 3;
const FINE_NEAREST: f64 = 3.0;
const FINE_RECIPROCALS: [f64; FINE_POINTS] = [
    -1.0 / 5040.0,
    1.0 / 720.0,
    -1.0 / 240.0,
    1.0 / 144.0,
    -1.0 / 144.0,
    1.0 / 240.0,
    -1.0 / 720.0,
    1.0 / 5040.0,
];

#[cfg(test)]
mod tests {
    use std::f64::consts::TAU;

    use super::*;
    use crate::dsp::testing::{RATE, TENTH_SECOND, TWO_SECONDS};
    use crate::dsp::DECIBELS_A_POWER_DECADE;

    /// How a read is made between the samples.
    enum ReadInterpolation {
        Cubic,
        Fine,
    }

    /// How far a read strays from a tone read at a delay that swings as a fast horn's does, in decibels against the
    /// tone.
    fn read_error(hertz: f64, reading: &ReadInterpolation) -> f64 {
        let (middle, swing, turns) = (12.0, 6.5, 7.0);
        let longest = 64;
        let mut line = DelayLine::new(longest);
        let (mut error, mut tone) = (0.0, 0.0);
        for place in 0..TWO_SECONDS {
            let time = place as f64 / RATE;
            line.push((TAU * hertz * time).sin());
            let delay = middle + swing * (TAU * turns * time).sin();
            let exact = (TAU * hertz * (time - delay / RATE)).sin();
            let read = match reading {
                ReadInterpolation::Cubic => line.read(delay),
                ReadInterpolation::Fine => line.read_fine(delay),
            };
            if place > TENTH_SECOND {
                error += (read - exact) * (read - exact);
                tone += exact * exact;
            }
        }
        DECIBELS_A_POWER_DECADE * (error / tone).log10()
    }

    /// The fine read follows a high tone at a moving delay far more truly than the cubic: a 5 kHz tone within -90 dB,
    /// where the cubic strays to -47 dB, and a 9 kHz tone within -50 dB, where the cubic strays to -30 dB.
    #[test]
    fn the_fine_read_follows_high_tones_at_a_moving_delay() {
        let (high, higher) = (5_000.0, 9_000.0);
        let (high_most, higher_most) = (-90.0, -50.0);
        let (cubic_high_least, cubic_higher_least) = (-50.0, -35.0);
        assert!(read_error(high, &ReadInterpolation::Fine) < high_most);
        assert!(read_error(higher, &ReadInterpolation::Fine) < higher_most);
        assert!(read_error(high, &ReadInterpolation::Cubic) > cubic_high_least);
        assert!(read_error(higher, &ReadInterpolation::Cubic) > cubic_higher_least);
    }
}
