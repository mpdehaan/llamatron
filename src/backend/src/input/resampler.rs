// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reading captured sound at a place between its frames: a windowed sinc filter whose cutoff is below half the lower of
//! the two rates, so that sound crosses from one sample rate to another at its own pitch and with nothing folded back
//! into what is heard.

use std::f64::consts::PI;

use crate::constants::audio::STEREO;

/// One frame of captured sound, its left and its right.
pub(crate) type Frame = [f32; STEREO];

/// How many frames on each side of a place its value is worked out from.
pub(crate) const REACH: usize = 32;
/// How many places between two frames the filter is worked out at, the values between them read off a straight line.
const PLACES: usize = 512;
/// The share of the lower rate's half that the filter passes, the rest left for its slope.
const PASSED: f64 = 0.94;
/// The shape of the window: how far the filter silences what it stops, about 100 dB.
const WINDOW_SHAPE: f64 = 10.0;
/// How many terms of the window's series are added up, enough for the last to change nothing.
const SERIES_TERMS: usize = 32;

/// The filter for one pair of rates: at each place between two frames, the weight of each frame around it.
pub(crate) struct InputResampler {
    weights: Vec<f32>,
}

/// The modified Bessel function of the first kind and order 0, by its power series.
fn bessel(value: f64) -> f64 {
    let half = value / 2.0;
    let mut term = 1.0;
    (1..=SERIES_TERMS)
        .map(|place| {
            term *= half * half / (place * place) as f64;
            term
        })
        .sum::<f64>()
        + 1.0
}

/// How much of a frame at a distance from the place, in frames, a filter passing a share of the rate's half takes.
fn weight(distance: f64, passed: f64) -> f64 {
    let across = distance / REACH as f64;
    if across.abs() >= 1.0 {
        return 0.0;
    }
    let window = bessel(WINDOW_SHAPE * (1.0 - across * across).sqrt()) / bessel(WINDOW_SHAPE);
    let turned = PI * distance * passed;
    let sinc = if distance == 0.0 { 1.0 } else { turned.sin() / turned };
    passed * sinc * window
}

impl InputResampler {
    /// The filter for sound captured at one rate and played at another, made away from the audio thread.
    pub(crate) fn new(captured_rate: f64, played_rate: f64) -> InputResampler {
        let passed = PASSED * (played_rate / captured_rate).min(1.0);
        let row = |place: usize| {
            let between = place as f64 / PLACES as f64;
            let row: Vec<f64> = (0..REACH + REACH)
                .map(|frame| weight(frame as f64 - (REACH - 1) as f64 - between, passed))
                .collect();
            // Each row adds up to one, so that a level that does not move stays exactly as it is.
            let sum: f64 = row.iter().sum();
            row.into_iter().map(move |weight| (weight / sum) as f32)
        };
        InputResampler { weights: (0..=PLACES).flat_map(row).collect() }
    }

    /// The sound at a share from 0 to 1 of the way from the middle frame before a place to the one after, from the frames
    /// around it: `REACH` before and `REACH` after.
    #[inline]
    pub(crate) fn read(&self, around: &[Frame], between: f64) -> Frame {
        let reached = REACH + REACH;
        let place = between * PLACES as f64;
        let row = (place as usize).min(PLACES - 1);
        let toward = (place - row as f64) as f32;
        let (first, second) = self.weights[row * reached..].split_at(reached);
        let mut sum = [0.0_f32; STEREO];
        for ((frame, first), second) in around.iter().zip(first).zip(second) {
            let weight = first + (second - first) * toward;
            sum[0] += frame[0] * weight;
            sum[1] += frame[1] * weight;
        }
        sum
    }
}
