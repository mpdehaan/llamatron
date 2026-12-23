// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The arithmetic and the delay memory: sixteen-bit words in one memory of 16,384, and coefficients of thirty-seconds.

use super::INNER_RATE;
use crate::dsp::response::{one_pole_low, Response};

/// How many words the memory holds.
pub(super) const WORDS: usize = 16_384;
const MASK: usize = WORDS - 1;
/// A coefficient of one.
pub(super) const ONE: i32 = 32;
const LOWEST: i32 = -32_768;
const HIGHEST: i32 = 32_767;

/// A sum of products as a word, cut off toward zero and held at the ends.
#[inline]
pub(super) fn word_of(sum: i32) -> i32 {
    (sum / ONE).clamp(LOWEST, HIGHEST)
}

/// A coefficient's thirty-seconds.
pub(super) fn thirty_seconds(value: f64) -> i32 {
    (value * ONE as f64).round() as i32
}

/// A stretch of the memory, read by how many samples ago a word was written.
#[derive(Clone, Copy)]
pub(super) struct Region {
    base: usize,
    pub(super) length: usize,
}

impl Region {
    /// Where the next stretch begins.
    #[cfg(test)]
    #[cfg(test)]
    pub(super) fn end(self) -> usize {
        self.base + self.length + 1
    }
}

/// Gives out the memory's stretches.
#[derive(Default)]
pub(super) struct Allotment {
    used: usize,
}

impl Allotment {
    /// A stretch read up to `length` samples ago, and `reach` further.
    pub(super) fn region(&mut self, length: usize, reach: usize) -> Region {
        let base = self.used;
        self.used += length + reach + 1;
        Region { base, length }
    }
}

pub(super) struct Memory {
    words: Box<[i16; WORDS]>,
    now: usize,
}

impl Memory {
    pub(super) fn new() -> Memory {
        Memory { words: Box::new([0; WORDS]), now: 0 }
    }

    pub(super) fn reset(&mut self) {
        self.words.fill(0);
    }

    /// Go on a sample.
    #[inline]
    pub(super) fn advance(&mut self) {
        self.now = self.now.wrapping_sub(1) & MASK;
    }

    #[inline]
    pub(super) fn write(&mut self, region: Region, word: i32) {
        self.words[(self.now + region.base) & MASK] = word as i16;
    }

    #[inline]
    pub(super) fn read(&self, region: Region, ago: usize) -> i32 {
        self.words[(self.now + region.base + ago) & MASK] as i32
    }

    /// A word between two samples, a number of thirty-seconds of a sample away from `ago`.
    #[inline]
    pub(super) fn read_between(&self, region: Region, ago: usize, moved: i32) -> i32 {
        let place = ago as i32 * ONE + moved;
        let whole = (place / ONE) as usize;
        let share = place % ONE;
        let near = self.read(region, whole);
        let far = self.read(region, whole + 1);
        word_of(near * (ONE - share) + far * share)
    }
}

/// A one-pole low pass, kept in finer steps than a word.
#[derive(Clone, Copy)]
pub(super) struct LowPass {
    share: i32,
    state: i32,
}

impl LowPass {
    pub(super) fn new(share: i32) -> LowPass {
        LowPass { share, state: 0 }
    }

    /// What the low pass does to a steady sine of a frequency.
    pub(super) fn response(&self, hertz: f64) -> Response {
        one_pole_low(f64::from(self.share) / f64::from(ONE), hertz, INNER_RATE)
    }

    pub(super) fn reset(&mut self) {
        self.state = 0;
    }

    /// Go on from the state of the low pass an edit replaces, keeping its own share.
    pub(super) fn carry(&mut self, from: &LowPass) {
        self.state = from.state;
    }

    #[inline]
    pub(super) fn process(&mut self, input: i32) -> i32 {
        self.state += (input * ONE - self.state) * self.share / ONE;
        self.state / ONE
    }
}

/// A slow triangle, a number of samples long.
#[derive(Clone, Copy)]
pub(super) struct Triangle {
    period: i32,
    place: i32,
}

/// What a triangle's whole swing up or down is, against its period.
const SWING: i32 = 4;

impl Triangle {
    pub(super) fn new(period: i32) -> Triangle {
        Triangle { period, place: 0 }
    }

    /// Go on from where the triangle an edit replaces stood in its period.
    pub(super) fn carry(&mut self, from: &Triangle) {
        self.place = from.place % self.period.max(1);
    }

    /// Its value now, from minus `depth` to `depth`.
    #[inline]
    pub(super) fn next(&mut self, depth: i32) -> i32 {
        self.place += 1;
        if self.place >= self.period {
            self.place = 0;
        }
        let from_middle = (self.place - self.period / 2).abs();
        let turn = from_middle * SWING - self.period;
        (turn as i64 * depth as i64 / self.period as i64) as i32
    }
}
