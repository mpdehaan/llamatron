// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Karplus-Strong drum: a waveguide whose samples flip sign at random.

use super::{length, Strike, HIGHEST_SHARE};
use crate::dsp::{self, Biquad, Random, BUTTERWORTH_Q, DECIBEL_BASE};

/// Karplus and Strong's drum, a waveguide: a burst of noise circulating in a delay line a period long, each pass averaged
/// with its neighbor, which dulls and fades it, and each sample's sign flipped at random by Shape, which turns a plucked
/// string into a drum; Color brightens the burst and the averaging, Sweep drops the pitch at the start.
/// The Karplus-Strong drum's voicing: its pitch's lowest in hertz and Pitch's span; its shortest decay and Decay's span;
/// the shortest line; the burst's darkest low pass, how far Color opens it, part fixed and part by velocity; the line's
/// loss over its decay, in decades of amplitude; how far Shape flips signs; the averaging's dullest share and Color's
/// span; and how long Sweep's drop lasts.
const KARPLUS_LOWEST_HERTZ: f64 = 50.0;
const KARPLUS_PITCH_SPAN: f64 = 16.0;
const KARPLUS_SHORTEST_DECAY: f64 = 0.05;
const KARPLUS_DECAY_SPAN: f64 = 40.0;
const KARPLUS_SHORTEST_LINE: usize = 2;
const KARPLUS_DARKEST_HERTZ: f64 = 500.0;
const KARPLUS_COLOR_HERTZ: f64 = 15000.0;
const KARPLUS_FIXED_OPENING: f64 = 0.6;
const KARPLUS_VELOCITY_OPENING: f64 = 0.4;
const KARPLUS_LOSS_DECADES: f64 = -3.0;
const KARPLUS_MOST_FLIPPING: f64 = 0.5;
const KARPLUS_DULLEST: f64 = 0.5;
const KARPLUS_BRIGHTENING: f64 = 0.45;
const KARPLUS_DROP_SECONDS: f64 = 0.03;

pub(super) fn karplus_drum(strike: &Strike, noise: &mut Random) -> Vec<f64> {
    let rate = strike.rate;
    let frequency = KARPLUS_LOWEST_HERTZ * KARPLUS_PITCH_SPAN.powf(strike.pitch) * strike.tuning;
    let decay = KARPLUS_SHORTEST_DECAY * KARPLUS_DECAY_SPAN.powf(strike.decay);
    let total = length(decay, rate);
    let period = ((rate / frequency).round() as usize).max(KARPLUS_SHORTEST_LINE);
    let mut line: Vec<f64> = (0..period).map(|_| noise.normal()).collect();
    if strike.color < 1.0 {
        let opening = KARPLUS_FIXED_OPENING + KARPLUS_VELOCITY_OPENING * strike.hardness;
        let cutoff = (KARPLUS_DARKEST_HERTZ + KARPLUS_COLOR_HERTZ * strike.color * opening)
            .min(rate * HIGHEST_SHARE);
        dsp::filtered(
            &mut [Biquad::low_pass(cutoff, BUTTERWORTH_Q, rate)],
            &mut line,
        );
    }
    let loss = DECIBEL_BASE.powf(KARPLUS_LOSS_DECADES * period as f64 / (decay * rate));
    let blend = 1.0 - strike.shape * KARPLUS_MOST_FLIPPING;
    let bright = KARPLUS_DULLEST + KARPLUS_BRIGHTENING * strike.color;
    let mut out = Vec::with_capacity(total);
    while out.len() < total {
        let since = out.len() as f64 / rate;
        let length =
            ((period as f64 / (1.0 + strike.sweep * (-since / KARPLUS_DROP_SECONDS).exp())).round()
                as usize)
                .max(KARPLUS_SHORTEST_LINE);
        if length != line.len() {
            line = resampled(&line, length);
        }
        let last = line[length - 1];
        let mut previous = last;
        for sample in line.iter_mut() {
            let averaged = bright * *sample + (1.0 - bright) * previous;
            previous = *sample;
            let sign = if noise.uniform() < blend { 1.0 } else { -1.0 };
            *sample = averaged * sign * loss;
        }
        let take = length.min(total - out.len());
        out.extend_from_slice(&line[..take]);
    }
    out
}

/// A line stretched or squeezed to a new length by linear interpolation.
fn resampled(line: &[f64], length: usize) -> Vec<f64> {
    let span = (line.len() - 1) as f64;
    (0..length)
        .map(|place| {
            let position = place as f64 * span / (length - 1).max(1) as f64;
            let whole = position.floor() as usize;
            let next = (whole + 1).min(line.len() - 1);
            line[whole] + (line[next] - line[whole]) * (position - whole as f64)
        })
        .collect()
}
