// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The waves that Glitch1's Wave gauge sweeps through, as the integrals of their cycles.

use std::f64::consts::{FRAC_PI_2, TAU};
use std::sync::OnceLock;

use crate::dsp::blep::naive_triangle;
use crate::FULL_PERCENT;

const POINTS: usize = 2048;
const QUARTER_CYCLE: f64 = 0.25;
const HALF_CYCLE: f64 = 0.5;

/// One wave of the sweep.
#[derive(Clone, Copy)]
enum SweptWave {
    /// The sine, the triangle and the saw start from 0.
    Sine,
    Triangle,
    Saw,
    /// A pulse by the share of its cycle it is high.
    Pulse(f64),
    /// The bits of a shift register, a pattern from its first step.
    Bits(&'static [u8]),
    /// A sine folded back on itself, by how far it is driven.
    Folded(f64),
}

/// The waves in the gauge's order, evenly spaced along it: the plain waves, the pulses from the thinnest to a square, as
/// loud as the bits after it, the bits from the shortest pattern to the longest, and the folds from the fewest to the
/// most.
const SWEEP: [SweptWave; 15] = [
    SweptWave::Sine,
    SweptWave::Triangle,
    SweptWave::Saw,
    SweptWave::Pulse(0.06),
    SweptWave::Pulse(0.15),
    SweptWave::Pulse(0.3),
    SweptWave::Pulse(0.5),
    SweptWave::Bits(&[1, 1, 0, 1, 0, 0, 0]),
    SweptWave::Bits(&[1, 1, 1, 1, 0, 1, 0, 1, 1, 0, 0, 1, 0, 0, 0]),
    SweptWave::Bits(&[1, 0, 1, 1, 1, 0, 0, 0, 1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 0, 0]),
    SweptWave::Bits(&[
        1, 1, 0, 0, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1, 0, 1, 1, 1, 0, 1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 1, 0,
    ]),
    SweptWave::Folded(1.5),
    SweptWave::Folded(2.5),
    SweptWave::Folded(4.0),
    SweptWave::Folded(7.0),
];
const LAST_WAVE: usize = SWEEP.len() - 1;

/// Where the first pulse, the first bits and the first fold stand in the sweep, in percent of the gauge.
pub(crate) const PULSES_FROM: i64 = percent_of(3);
pub(crate) const BITS_FROM: i64 = percent_of(7);
pub(crate) const FOLDS_FROM: i64 = percent_of(11);

/// The first whole percent of the gauge at or past a wave's place in the sweep.
const fn percent_of(place: i64) -> i64 {
    let last = LAST_WAVE as i64;
    (place * FULL_PERCENT + last - 1) / last
}

impl SweptWave {
    fn value(self, phase: f64) -> f64 {
        match self {
            SweptWave::Sine => (TAU * phase).sin(),
            SweptWave::Triangle => naive_triangle((phase + QUARTER_CYCLE).fract()),
            SweptWave::Saw => 2.0 * (phase + HALF_CYCLE).fract() - 1.0,
            SweptWave::Pulse(width) => sign(phase < width),
            SweptWave::Bits(bits) => sign(bits[(phase * bits.len() as f64) as usize] == 1),
            SweptWave::Folded(gain) => (FRAC_PI_2 * gain * (TAU * phase).sin()).sin(),
        }
    }
}

fn sign(is_high: bool) -> f64 {
    if is_high {
        1.0
    } else {
        -1.0
    }
}

/// The integral of one wave without its offset, at each point of its cycle, and how far the wave then reaches from 0.
struct Integral {
    points: Vec<f64>,
    peak: f64,
}

impl Integral {
    fn of(wave: SweptWave) -> Integral {
        let phase_of = |point: usize| (point as f64 + HALF_CYCLE) / POINTS as f64;
        let values: Vec<f64> = (0..POINTS).map(|point| wave.value(phase_of(point))).collect();
        let mean = values.iter().sum::<f64>() / POINTS as f64;
        let mut points = vec![0.0];
        let mut sum = 0.0;
        for value in &values {
            sum += (value - mean) / POINTS as f64;
            points.push(sum);
        }
        let peak = values.iter().map(|value| (value - mean).abs()).fold(0.0, f64::max);
        Integral { points, peak }
    }

    #[inline]
    fn at(&self, position: f64) -> f64 {
        let place = (position - position.floor()) * POINTS as f64;
        let index = (place as usize).min(POINTS - 1);
        let (here, next) = (self.points[index], self.points[index + 1]);
        here + (next - here) * (place - index as f64)
    }
}

/// Every wave of the sweep.
pub(crate) struct WaveSweep {
    integrals: Vec<Integral>,
}

static WAVE_SWEEP: OnceLock<WaveSweep> = OnceLock::new();

impl WaveSweep {
    pub(crate) fn built() -> &'static WaveSweep {
        WAVE_SWEEP.get_or_init(|| WaveSweep {
            integrals: SWEEP.iter().map(|wave| Integral::of(*wave)).collect(),
        })
    }

    /// The average from one position to another, in cycles, at a place from the first wave to the last, from 0 to 1.
    #[inline]
    pub(crate) fn average(&self, place: f64, span: Span) -> f64 {
        let distance = span.to - span.from;
        self.between(place, |wave| (wave.at(span.to) - wave.at(span.from)) / distance)
    }

    /// How far the wave at a place reaches from 0.
    #[inline]
    pub(crate) fn peak(&self, place: f64) -> f64 {
        self.between(place, |wave| wave.peak)
    }

    /// What is read of the two waves either side of a place, each by how near it stands.
    #[inline]
    fn between(&self, place: f64, read: impl Fn(&Integral) -> f64) -> f64 {
        let place = place * LAST_WAVE as f64;
        let index = (place as usize).min(LAST_WAVE - 1);
        let share = place - index as f64;
        let first = read(&self.integrals[index]);
        if share == 0.0 {
            return first;
        }
        first + (read(&self.integrals[index + 1]) - first) * share
    }
}

/// From one position to another, in cycles.
#[derive(Clone, Copy)]
pub(crate) struct Span {
    pub(crate) from: f64,
    pub(crate) to: f64,
}
