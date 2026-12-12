// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The even clap: four bright bursts at set moments, and a dark tail that swells in.

use super::circuit::{brought_down, faster, NOISE_GAIN};
use super::{length, DrumHitInputs, HIGHEST_SHARE};
use crate::dsp::{Biquad, Random, BUTTERWORTH_Q};

const BURSTS: [f64; 4] = [0.0, 0.0098, 0.0215, 0.0314];
const CLOSEST: f64 = 0.6;
const SPACING_SPAN: f64 = 0.8;
const BURST_FALL: f64 = 0.003;
const LOWEST_HERTZ: f64 = 500.0;
const PITCH_SPAN: f64 = 3.7;
const BAND_Q: f64 = 2.13;
const BURST_LOW_HERTZ: f64 = 1_940.0;
const TAIL_TOP_HERTZ: f64 = 440.0;
const TAIL_SWELL: f64 = 0.012;
const SHORTEST_TAIL: f64 = 0.03;
const TAIL_SPAN: f64 = 9.0;
/// How many of its times a tail runs for.
const TAIL_TIMES: f64 = 5.0;
const MOST_TAIL: f64 = 5.0;
const SWEEP_LIFT: f64 = 0.5;

/// The bursts' level at a moment, each falling by itself.
fn bursts_level(seconds: f64, spacing: f64) -> f64 {
    BURSTS
        .iter()
        .map(|start| seconds - start * spacing)
        .filter(|since| *since >= 0.0)
        .map(|since| (-since / BURST_FALL).exp())
        .sum()
}

// The circuit's times and levels are from model909's write-up of the 1983 machine's circuits (DMDaudio, MIT); the recipe is
// our own.
pub(super) fn even_clap(strike: &DrumHitInputs, noise: &mut Random) -> Vec<f64> {
    let strike = faster(strike);
    let rate = strike.rate;
    let center =
        (LOWEST_HERTZ * PITCH_SPAN.powf(strike.pitch) * strike.tuning).min(rate * HIGHEST_SHARE);
    let spacing = CLOSEST + SPACING_SPAN * strike.color;
    let tail = SHORTEST_TAIL * TAIL_SPAN.powf(strike.decay);
    let tail_level = MOST_TAIL * strike.shape;
    let lifted = center * (1.0 + SWEEP_LIFT * strike.sweep * strike.hardness);
    let mut burst_band = Biquad::band_pass(lifted, BAND_Q, rate);
    let mut burst_low = Biquad::high_pass(BURST_LOW_HERTZ, BUTTERWORTH_Q, rate);
    let mut tail_band = Biquad::band_pass(center, BAND_Q, rate);
    let mut tail_top = Biquad::low_pass(TAIL_TOP_HERTZ, BUTTERWORTH_Q, rate);
    let mut body = Vec::new();
    for place in 0..length(tail * TAIL_TIMES, rate) {
        let t = place as f64 / rate;
        let drawn = noise.normal() * NOISE_GAIN;
        let bursts = burst_low.process(burst_band.process(drawn * bursts_level(t, spacing)));
        let swell = (-t / tail).exp() - (-t / TAIL_SWELL).exp();
        let rest = tail_top.process(tail_band.process(drawn * swell.max(0.0)));
        body.push(bursts + rest * tail_level);
    }
    brought_down(body)
}
