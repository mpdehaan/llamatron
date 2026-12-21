// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tone source an engine's every key sounds from, as a divide-down string machine's dividers or a tonewheel organ's
//! wheels: worked out once a sample for the whole instrument, a span of samples at a time, before its keys read it.
//!
//! The source runs on a clock of its own, the song's time as the source has run it, which every key reads alike. A bend
//! moves the clock, so that every key moves with it in exact proportion: the instrument's newest key's pitch
//! modulation, as a shared filter follows the newest key, held through each span and reached by a straight ramp of
//! the clock's speed across the next, so that the source's pitch never jumps.

use super::{HIGHEST_PITCH, LOWEST_PITCH};
use crate::dsp::{OCTAVE, SEMITONES_AN_OCTAVE};

/// How many samples a span of the source holds: about two thirds of a millisecond at 48 kHz, the longest a bend waits
/// to reach the source.
pub const SOURCE_SPAN: usize = 32;

/// A span of an instrument's chunk the source is worked out for: its place in the chunk, the song's sample it starts
/// on, how many samples it holds, and the newest key's pitch modulation, in semitones.
#[derive(Clone, Copy)]
pub struct SourceSpan {
    pub at: usize,
    pub first: i64,
    pub count: usize,
    pub bend: f64,
}

/// The source's clock: the song's time in seconds as the source has run it, the sample it runs to next, and its speed,
/// with each sample's time and step of the span worked out last.
pub(crate) struct SourceClock {
    seconds: f64,
    next: i64,
    speed: f64,
    rate: f64,
    /// The source's highest pitch, which no bend takes past the highest any oscillator plays.
    highest: f64,
    at: usize,
    pub(crate) times: [f64; SOURCE_SPAN],
    pub(crate) steps: [f64; SOURCE_SPAN],
}

impl SourceClock {
    /// A clock at the song's start, unbent, for a source whose highest pitch is given.
    pub(crate) fn new(rate: f64, highest: f64) -> SourceClock {
        SourceClock {
            seconds: 0.0,
            next: 0,
            speed: 1.0,
            rate,
            highest,
            at: 0,
            times: [0.0; SOURCE_SPAN],
            steps: [0.0; SOURCE_SPAN],
        }
    }

    /// Run the clock through a span: on from where it stopped, unbent, over any samples the instrument rested through,
    /// then each sample's step on a straight ramp from the last span's speed to the bend's.
    pub(crate) fn run(&mut self, span: SourceSpan) {
        self.seconds += (span.first - self.next) as f64 / self.rate;
        let bend = span.bend.clamp(LOWEST_PITCH - HIGHEST_PITCH, HIGHEST_PITCH - self.highest);
        let speed = OCTAVE.powf(bend / SEMITONES_AN_OCTAVE);
        let count = span.count.min(SOURCE_SPAN);
        for place in 0..count {
            let along = (place + 1) as f64 / count as f64;
            let step = (self.speed + (speed - self.speed) * along) / self.rate;
            self.seconds += step;
            self.times[place] = self.seconds;
            self.steps[place] = step;
        }
        self.speed = speed;
        self.next = span.first + count as i64;
        self.at = span.at;
    }

    /// Go on from the clock an edit replaces: its time, the sample it runs to next and its bend's speed, so that the
    /// source neither jumps back to the song's time nor loses its bend.
    pub(crate) fn carry(&mut self, from: &SourceClock) {
        self.seconds = from.seconds;
        self.next = from.next;
        self.speed = from.speed;
    }

    /// A sample's place in the span, from its place in the chunk.
    #[inline]
    pub(crate) fn place(&self, at: usize) -> usize {
        at - self.at
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::RATE;

    /// Unbent, the clock is the song's time, over spans played and samples rested through alike; bent up an octave, it
    /// runs twice as fast once its ramp is over.
    #[test]
    fn the_clock_keeps_the_songs_time_and_runs_at_its_bend() {
        let top = 120.0;
        let mut clock = SourceClock::new(RATE, top);
        let unbent = SourceSpan { at: 0, first: 0, count: SOURCE_SPAN, bend: 0.0 };
        clock.run(unbent);
        let rested = 1000;
        clock.run(SourceSpan { first: rested, ..unbent });
        let near = 1e-9;
        let last = SOURCE_SPAN - 1;
        assert!((clock.times[last] - (rested + SOURCE_SPAN as i64) as f64 / RATE).abs() < near);
        let octave = SEMITONES_AN_OCTAVE;
        let bent = SourceSpan { first: clock.next, bend: octave, ..unbent };
        clock.run(bent);
        clock.run(SourceSpan { first: clock.next, ..bent });
        assert!((clock.steps[0] * RATE - OCTAVE).abs() < near);
    }
}
