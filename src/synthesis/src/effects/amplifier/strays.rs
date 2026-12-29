// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The strongest tone in a second of sound that is not a harmonic of what is played, against the sound's strongest
//! partial.

use rustfft::num_complex::Complex;
use rustfft::FftPlanner;

use super::reference::HARD_CHORD_VOLTS;
use crate::dsp::testing::{sine, SECOND};
use crate::dsp::volts::VOLTS_A_SAMPLE;
use crate::dsp::{DECIBELS_A_POWER_DECADE, TWICE};

/// The frequencies in hertz between which a stray tone is heard.
const HEARD_HERTZ: std::ops::Range<usize> = 20..18_000;
/// How many hertz on either side of a harmonic are its own.
const HARMONIC_WIDTH: usize = 4;

/// A tone that does not belong, and its level under the strongest partial in decibels.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stray {
    pub(crate) hertz: usize,
    pub(crate) decibels: f64,
}

/// A high saw, whose harmonics fold to places between them.
pub(crate) const HIGH_SAW: StrayTone = StrayTone { hertz: 2_003, partials: 9, most: -50.0 };
/// The seconds that a tone plays before the second in which its strays are read.
const SETTLED_SECONDS: usize = 2;

/// A tone whose strays are read: its hertz, its partials, and the most that a stray may be against the strongest
/// partial, in decibels.
pub(crate) struct StrayTone {
    hertz: usize,
    partials: usize,
    pub(crate) most: f64,
}

impl StrayTone {
    /// The strongest stray that a process adds to the tone at the level of a hard chord, at the tests' rate.
    pub(crate) fn stray(&self, mut process: impl FnMut(f64) -> f64) -> Stray {
        let peak = HARD_CHORD_VOLTS * TWICE.sqrt() / VOLTS_A_SAMPLE;
        let partial = |n: usize, place| sine((self.hertz * n) as f64, peak, place) / n as f64;
        let sound = |place| (1..=self.partials).map(|n| partial(n, place)).sum::<f64>();
        let samples = 0..(SETTLED_SECONDS + 1) * SECOND;
        let out: Vec<f64> = samples.map(|place| process(sound(place))).collect();
        strongest_stray(&out[SETTLED_SECONDS * SECOND..], self.hertz)
    }
}

/// The strongest stray tone in a second of samples of a sound of a whole number of hertz, one bin a hertz.
fn strongest_stray(second: &[f64], fundamental: usize) -> Stray {
    let mut bins: Vec<Complex<f64>> =
        second.iter().map(|sample| Complex::new(*sample, 0.0)).collect();
    FftPlanner::new().plan_fft_forward(second.len()).process(&mut bins);
    let is_stray = |hertz: &usize| {
        let nearest = (hertz + fundamental / 2) / fundamental * fundamental;
        hertz.abs_diff(nearest) > HARMONIC_WIDTH
    };
    let power = |hertz: &usize| bins[*hertz].norm_sqr();
    let strongest = HEARD_HERTZ.map(|hertz| power(&hertz)).fold(0.0, f64::max);
    let hertz = HEARD_HERTZ
        .filter(is_stray)
        .max_by(|one, other| power(one).total_cmp(&power(other)))
        .unwrap_or(HEARD_HERTZ.start);
    Stray { hertz, decibels: DECIBELS_A_POWER_DECADE * (power(&hertz) / strongest).log10() }
}
