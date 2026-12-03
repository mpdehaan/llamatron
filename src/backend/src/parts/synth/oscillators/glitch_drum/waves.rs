// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The waves that each of Glitch Drum's sources goes through, as the integrals of their cycles.

use std::f64::consts::{FRAC_PI_2, TAU};
use std::sync::OnceLock;

use llamatron_names::spec;

use crate::dsp::blep::naive_triangle;

const POINTS: usize = 2048;
const WAVE_COUNT: usize = 4;
const SINE: usize = 0;
const TRIANGLE: usize = 1;
const SAW: usize = 2;
const LAST_PAIR: usize = WAVE_COUNT - 2;
const SOURCE_COUNT: usize = 4;
const QUARTER_CYCLE: f64 = 0.25;
const HALF_CYCLE: f64 = 0.5;
const PULSE_WIDTHS: [f64; WAVE_COUNT] = [0.5, 0.3, 0.15, 0.06];
const FOLD_GAINS: [f64; WAVE_COUNT] = [1.5, 2.5, 4.0, 7.0];
/// Bits of shift registers, a pattern in each, from the first step.
const BIT_PATTERNS: [&[u8]; WAVE_COUNT] = [
    &[1, 1, 0, 1, 0, 0, 0],
    &[1, 1, 1, 1, 0, 1, 0, 1, 1, 0, 0, 1, 0, 0, 0],
    &[1, 0, 1, 1, 1, 0, 0, 0, 1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 0, 0],
    &[
        1, 1, 0, 0, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1, 0, 1, 1, 1, 0, 1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 1, 0,
    ],
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Waves,
    Pulses,
    Bits,
    Folds,
}

impl Source {
    pub fn named(name: &str) -> Source {
        match name {
            spec::PULSES => Source::Pulses,
            spec::BITS => Source::Bits,
            spec::FOLDS => Source::Folds,
            _ => Source::Waves,
        }
    }

    fn value(self, wave: usize, phase: f64) -> f64 {
        match self {
            Source::Waves => plain_wave(wave, phase),
            Source::Pulses => sign(phase < PULSE_WIDTHS[wave]),
            Source::Bits => {
                let bits = BIT_PATTERNS[wave];
                sign(bits[(phase * bits.len() as f64) as usize] == 1)
            }
            Source::Folds => (FRAC_PI_2 * FOLD_GAINS[wave] * (TAU * phase).sin()).sin(),
        }
    }
}

/// A sine, a triangle, a saw or a square. The first three start from 0.
fn plain_wave(wave: usize, phase: f64) -> f64 {
    match wave {
        SINE => (TAU * phase).sin(),
        TRIANGLE => naive_triangle((phase + QUARTER_CYCLE).fract()),
        SAW => 2.0 * (phase + HALF_CYCLE).fract() - 1.0,
        _ => sign(phase < HALF_CYCLE),
    }
}

fn sign(is_high: bool) -> f64 {
    if is_high {
        1.0
    } else {
        -1.0
    }
}

/// The integral of one wave without its offset, at each point of its cycle.
struct Integral {
    points: Vec<f64>,
}

impl Integral {
    fn of(source: Source, wave: usize) -> Integral {
        let phase_of = |point: usize| (point as f64 + HALF_CYCLE) / POINTS as f64;
        let values: Vec<f64> = (0..POINTS)
            .map(|point| source.value(wave, phase_of(point)))
            .collect();
        let mean = values.iter().sum::<f64>() / POINTS as f64;
        let mut points = vec![0.0];
        let mut sum = 0.0;
        for value in &values {
            sum += (value - mean) / POINTS as f64;
            points.push(sum);
        }
        Integral { points }
    }

    #[inline]
    fn at(&self, position: f64) -> f64 {
        let place = (position - position.floor()) * POINTS as f64;
        let index = (place as usize).min(POINTS - 1);
        let (here, next) = (self.points[index], self.points[index + 1]);
        here + (next - here) * (place - index as f64)
    }
}

/// The four waves of a source.
pub struct SourceWaves {
    integrals: Vec<Integral>,
}

static SOURCES: OnceLock<Vec<SourceWaves>> = OnceLock::new();

impl SourceWaves {
    pub fn of(source: Source) -> &'static SourceWaves {
        let sources = SOURCES.get_or_init(SourceWaves::build_all);
        &sources[source as usize]
    }

    fn build_all() -> Vec<SourceWaves> {
        let sources: [Source; SOURCE_COUNT] =
            [Source::Waves, Source::Pulses, Source::Bits, Source::Folds];
        let built = sources.iter().map(|source| SourceWaves {
            integrals: (0..WAVE_COUNT)
                .map(|wave| Integral::of(*source, wave))
                .collect(),
        });
        built.collect()
    }

    /// The average from one position to another, in cycles, at a place from the first wave to the last.
    #[inline]
    pub fn average(&self, morph: f64, span: Span) -> f64 {
        let place = morph * (WAVE_COUNT - 1) as f64;
        let index = (place as usize).min(LAST_PAIR);
        let share = place - index as f64;
        let distance = span.to - span.from;
        let wave = |integral: &Integral| (integral.at(span.to) - integral.at(span.from)) / distance;
        let first = wave(&self.integrals[index]);
        if share == 0.0 {
            return first;
        }
        first + (wave(&self.integrals[index + 1]) - first) * share
    }
}

/// From one position to another, in cycles.
#[derive(Clone, Copy)]
pub struct Span {
    pub from: f64,
    pub to: f64,
}
