// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Band-limited waves made from a phase, every sample: the saw's, the square's and the pulse's jumps smoothed over two
//! samples either side by a polyBLEP whose kernel is the cubic B-spline, and the triangle's corners rounded alike by the
//! matching polyBLAMP, so that a wave stays clean wherever its pitch goes, under glide, vibrato and audio-rate FM, with
//! no table to choose. Above a quarter of the rate, where two samples either side would overlap the next jump, the
//! two-sample polyBLEP takes over. The sine needs nothing. Used by Basic, the SID's pulse and Asheville; the LFOs use
//! the two-sample polyBLEP alone. A hard-synced wave, whose jump falls between samples at the master's reset, is smoothed by the
//! one-sample-delayed form instead, a correction in this sample and the next.
//!
//! After stmlib's ThisBlepSample and NextBlepSample (stmlib/dsp/polyblep.h) and the oscillators of Mutable Instruments'
//! Plaits (plaits/dsp/oscillator/), by Emilie Gillet, MIT; and, for the four-sample corrections, after the
//! B-spline polyBLEP and polyBLAMP of Välimäki, Pekonen and Nam, "Perceptually informed synthesis of bandlimited
//! classical waveforms using integrated polynomial interpolation" (JASA 2012), and Esqueda, Välimäki and Bilbao,
//! "Rounding corners with BLAMP" (DAFx 2016). The residuals are integrated here from the cubic B-spline; the
//! implementation is our own.

/// The widest step a sample at which the four-sample corrections fit: beyond it, two samples either side of one jump
/// would reach the next.
const WIDE_STEP: f64 = 0.25;
/// Half a cycle a sample, the band's top, past which no correction is made; and a wave's full jump of two, from -1 to 1
/// or back, which every wave the backend draws makes.
const HALF_CYCLE: f64 = 0.5;
pub(crate) const JUMP: f64 = 2.0;
/// The B-spline kernel's reach, two samples either side of a jump or a corner.
const KERNEL_REACH: f64 = 2.0;
/// The integrated cubic B-spline's step residual: beyond a sample, (2 - s)^4 / 4!; within one, a half plus
/// (-4s + 2s^3 - 0.75s^4) / 6.
const FOURTH: i32 = 4;
const FOUR_FACTORIAL: f64 = 24.0;
const STEP_RESIDUAL_HALF: f64 = 0.5;
const STEP_RESIDUAL_LINEAR: f64 = 4.0;
const STEP_RESIDUAL_CUBIC: f64 = 2.0;
const STEP_RESIDUAL_QUARTIC: f64 = 0.75;
const CUBE: i32 = 3;
const SPLINE_DIVISOR: f64 = 6.0;
/// The ramp residual, its integral: beyond a sample, (2 - s)^5 / 5!; within one, 1/5! + 0.225 - 0.5s plus
/// (2s^2 - 0.5s^4 + 0.15s^5) / 6.
const FIFTH: i32 = 5;
const FIVE_FACTORIAL: f64 = 120.0;
const RAMP_RESIDUAL_CONSTANT: f64 = 0.225;
const RAMP_RESIDUAL_LINEAR: f64 = 0.5;
const RAMP_RESIDUAL_SQUARE: f64 = 2.0;
const RAMP_RESIDUAL_QUARTIC: f64 = 0.5;
const RAMP_RESIDUAL_QUINTIC: f64 = 0.15;
const SQUARE: i32 = 2;
/// The one-sample-delayed BLEP's halving of its share's square, and its integral's sixth of its share's cube.
const DELAYED_HALF: f64 = 0.5;
const DELAYED_SIXTH: f64 = 6.0;

/// The two-sided polyBLEP's correction near a jump of two at a cycle's start, at a place in the cycle and a step a sample.
#[inline]
pub(crate) fn blep(place: f64, step: f64) -> f64 {
    if step <= 0.0 || step >= HALF_CYCLE {
        return 0.0;
    }
    if place < step {
        let t = place / step;
        JUMP * t - t * t - 1.0
    } else if place > 1.0 - step {
        let t = (place - 1.0) / step;
        t * t + JUMP * t + 1.0
    } else {
        0.0
    }
}

/// The integrated cubic B-spline's distance from a unit step, at some samples from the step on its near side: what a
/// band-limited step still lacks before it, and, negated, what it still has to come down after.
#[inline]
fn spline_step_residual(samples: f64) -> f64 {
    if samples >= KERNEL_REACH {
        0.0
    } else if samples >= 1.0 {
        (KERNEL_REACH - samples).powi(FOURTH) / FOUR_FACTORIAL
    } else {
        STEP_RESIDUAL_HALF
            + (-STEP_RESIDUAL_LINEAR * samples + STEP_RESIDUAL_CUBIC * samples.powi(CUBE)
                - STEP_RESIDUAL_QUARTIC * samples.powi(FOURTH))
                / SPLINE_DIVISOR
    }
}

/// The integrated residual's own integral, the band-limited ramp's distance from a corner of unit change of slope a
/// sample, some samples from the corner on either side.
#[inline]
fn spline_ramp_residual(samples: f64) -> f64 {
    let samples = samples.abs();
    if samples >= KERNEL_REACH {
        0.0
    } else if samples >= 1.0 {
        (KERNEL_REACH - samples).powi(FIFTH) / FIVE_FACTORIAL
    } else {
        1.0 / FIVE_FACTORIAL + RAMP_RESIDUAL_CONSTANT - RAMP_RESIDUAL_LINEAR * samples
            + (RAMP_RESIDUAL_SQUARE * samples.powi(SQUARE)
                - RAMP_RESIDUAL_QUARTIC * samples.powi(FOURTH)
                + RAMP_RESIDUAL_QUINTIC * samples.powi(FIFTH))
                / SPLINE_DIVISOR
    }
}

/// The correction near a jump of two at a cycle's start, at a place in the cycle and a step a sample: four samples wide
/// where they fit, else two.
#[inline]
pub(crate) fn wide_blep(place: f64, step: f64) -> f64 {
    if step <= 0.0 || step >= WIDE_STEP {
        return blep(place, step);
    }
    let reach = KERNEL_REACH * step;
    if place < reach {
        -JUMP * spline_step_residual(place / step)
    } else if place > 1.0 - reach {
        JUMP * spline_step_residual((1.0 - place) / step)
    } else {
        0.0
    }
}

/// The correction near a corner at a cycle's start whose slope rises by some amount a cycle, at a place and a step:
/// four samples wide where they fit, none where they do not, as a corner aliases far less than a jump.
#[inline]
pub(crate) fn wide_blamp(place: f64, step: f64, rise: f64) -> f64 {
    if step <= 0.0 || step >= WIDE_STEP {
        return 0.0;
    }
    let from_corner = if place < HALF_CYCLE { place } else { place - 1.0 };
    rise * step * spline_ramp_residual(from_corner / step)
}

/// A rising saw from -1 to 1.
#[inline]
pub(crate) fn saw(place: f64, step: f64) -> f64 {
    JUMP * place - 1.0 - wide_blep(place, step)
}

/// A pulse high for the first share of its cycle its width gives, low for the rest.
#[inline]
pub(crate) fn pulse(place: f64, step: f64, width: f64) -> f64 {
    let level = if place < width { 1.0 } else { -1.0 };
    level + wide_blep(place, step) - wide_blep((place - width).rem_euclid(1.0), step)
}

/// The triangle's slope, four a cycle up and four down, which turns by eight at each corner.
const TRIANGLE_TURN: f64 = 8.0;
pub(crate) const TRIANGLE_SLOPE: f64 = 4.0;

/// A triangle, its two corners rounded: the bottom at the cycle's start, where the slope turns up, and the top at its
/// middle, where it turns down.
#[inline]
pub(crate) fn triangle(place: f64, step: f64) -> f64 {
    let bottom = wide_blamp(place, step, TRIANGLE_TURN);
    let top = wide_blamp((place + HALF_CYCLE).fract(), step, -TRIANGLE_TURN);
    naive_triangle(place) + bottom + top
}

/// A triangle with sharp corners, for a hard-synced wave whose corrections are its own.
#[inline]
pub(crate) fn naive_triangle(place: f64) -> f64 {
    1.0 - TRIANGLE_SLOPE * (place - HALF_CYCLE).abs()
}

/// A sine.
#[inline]
pub(crate) fn sine(place: f64) -> f64 {
    (std::f64::consts::TAU * place).sin()
}

/// The narrow pulse's width, as a share of a cycle.
pub(crate) const NARROW_WIDTH: f64 = 0.16;
/// A continuous Shape's span is three equal parts: triangle to saw, saw to square, square to narrow pulse.
const SHAPE_PARTS: f64 = 3.0;

/// How much of each wave a continuous Shape from 0 to 1 mixes, and its pulse's width: a triangle at 0, a saw at a
/// third, a square at two thirds and a narrow pulse at 1, each faded into the next, the square into the narrow pulse by
/// its width.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct WaveMix {
    triangle: f64,
    saw: f64,
    pub(crate) pulse: f64,
    pub(crate) width: f64,
}

impl WaveMix {
    /// The mix at a Shape.
    #[inline]
    pub(crate) fn at(shape: f64) -> WaveMix {
        let part = 1.0 / SHAPE_PARTS;
        if shape < part {
            let along = shape / part;
            WaveMix { triangle: 1.0 - along, saw: along, pulse: 0.0, width: HALF_CYCLE }
        } else if shape < 2.0 * part {
            let along = (shape - part) / part;
            WaveMix { triangle: 0.0, saw: 1.0 - along, pulse: along, width: HALF_CYCLE }
        } else {
            let along = (shape - 2.0 * part) / part;
            let width = HALF_CYCLE + (NARROW_WIDTH - HALF_CYCLE) * along;
            WaveMix { triangle: 0.0, saw: 0.0, pulse: 1.0, width }
        }
    }

    /// Its triangle and its saw at a place and a step, without its pulse.
    #[inline]
    pub(crate) fn triangle_and_saw(&self, place: f64, step: f64) -> f64 {
        let part = |level: f64, wave: fn(f64, f64) -> f64| {
            if level > 0.0 {
                wave(place, step) * level
            } else {
                0.0
            }
        };
        part(self.triangle, triangle) + part(self.saw, saw)
    }
}

/// The one-sample-delayed BLEP's share of a jump falling a fraction of a sample before this sample's end, in this sample.
// After stmlib's ThisBlepSample (stmlib/dsp/polyblep.h, Emilie Gillet, MIT).
#[inline]
pub(crate) fn this_sample(fraction: f64) -> f64 {
    DELAYED_HALF * fraction * fraction
}

/// Its share in the next sample.
// After stmlib's NextBlepSample (stmlib/dsp/polyblep.h, Emilie Gillet, MIT).
#[inline]
pub(crate) fn next_sample(fraction: f64) -> f64 {
    let rest = 1.0 - fraction;
    -DELAYED_HALF * rest * rest
}

/// The one-sample-delayed correction's share of a corner of unit change of slope a sample, falling a fraction of a
/// sample before this sample's end, in this sample: the step's integral.
#[inline]
pub(crate) fn this_corner(fraction: f64) -> f64 {
    fraction.powi(CUBE) / DELAYED_SIXTH
}

/// Its share in the next sample.
#[inline]
pub(crate) fn next_corner(fraction: f64) -> f64 {
    (1.0 - fraction).powi(CUBE) / DELAYED_SIXTH
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::SECOND;

    /// Two seconds of a wave at a whole number of hertz.
    fn played(hertz: usize, wave: impl Fn(f64, f64) -> f64) -> Vec<f32> {
        let step = hertz as f64 / SECOND as f64;
        (0..SECOND + SECOND)
            .map(|sample| wave((sample as f64 * step).fract(), step) as f32)
            .collect()
    }

    /// The band-limited waves stay clean on a high note: at 3 kHz the saw's stray tones lie 35 dB and the triangle's 50 dB
    /// under their harmonics, and near the top of the band, at 13 kHz, the saw's still lie 10 dB under.
    #[test]
    fn the_band_limited_waves_stay_clean_on_high_notes() {
        use crate::dsp::spectrum::stray_decibels;
        let (high, highest) = (2_999, 13_001);
        let (saw_clean, triangle_clean, top_clean) = (-35.0, -50.0, -10.0);
        let saw_stray = stray_decibels(&played(high, saw), SECOND, high);
        assert!(saw_stray < saw_clean, "saw at 3 kHz: {saw_stray:.1} dB");
        let triangle_stray = stray_decibels(&played(high, triangle), SECOND, high);
        assert!(triangle_stray < triangle_clean, "triangle at 3 kHz: {triangle_stray:.1} dB");
        let top_stray = stray_decibels(&played(highest, saw), SECOND, highest);
        assert!(top_stray < top_clean, "saw at 13 kHz: {top_stray:.1} dB");
    }
}
