// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The clap: noise bursts in a row, then a tail.

use super::{length, Strike, HIGHEST_SHARE, T60};
use crate::dsp::{self, band_pass_pair, Random, DECIBELS_A_DECADE, DECIBEL_BASE};

/// The clap's voicing: its band's lowest center in hertz and Pitch's span; its shortest decay and Decay's span; its
/// fewest bursts and the most Color adds; the bursts' widest spacing and how much Color narrows it; each burst's random
/// lateness; its tail's quietest level in decibels and Shape's span; each burst's longest fall and how much velocity
/// quickens it, and its rise; Sweep's lift of the band; and the band's width.
const CLAP_LOWEST_HERTZ: f64 = 700.0;
const CLAP_PITCH_SPAN: f64 = 4.0;
const CLAP_SHORTEST_DECAY: f64 = 0.08;
const CLAP_DECAY_SPAN: f64 = 15.0;
const CLAP_FEWEST_BURSTS: usize = 3;
const CLAP_MORE_BURSTS: f64 = 3.0;
const CLAP_WIDEST_SPACING: f64 = 0.014;
const CLAP_NARROWING: f64 = 0.007;
const CLAP_LATENESS: f64 = 0.001;
const CLAP_QUIETEST_TAIL_DB: f64 = -30.0;
const CLAP_TAIL_SPAN_DB: f64 = 30.0;
const CLAP_LONGEST_FALL: f64 = 0.006;
const CLAP_QUICKENING: f64 = 0.004;
const CLAP_RISE_SECONDS: f64 = 0.0015;
const CLAP_SWEEP_LIFT: f64 = 0.3;
const CLAP_BAND_Q: f64 = 2.0;

/// The clap: a few noise bursts in quick succession, then a tail, through a band pass.
pub(super) fn clap(strike: &Strike, noise: &mut Random) -> Vec<f64> {
    let rate = strike.rate;
    let center = (CLAP_LOWEST_HERTZ * CLAP_PITCH_SPAN.powf(strike.pitch) * strike.tuning)
        .min(rate * HIGHEST_SHARE);
    let decay = CLAP_SHORTEST_DECAY * CLAP_DECAY_SPAN.powf(strike.decay);
    let bursts = CLAP_FEWEST_BURSTS + (CLAP_MORE_BURSTS * strike.color).round() as usize;
    let spacing = CLAP_WIDEST_SPACING - CLAP_NARROWING * strike.color;
    let count = length(bursts as f64 * spacing + decay, rate);
    let starts: Vec<f64> = (0..bursts)
        .map(|burst| burst as f64 * spacing + noise.between(0.0, CLAP_LATENESS))
        .collect();
    let last = (bursts - 1) as f64 * spacing;
    let tail_level = DECIBEL_BASE
        .powf((CLAP_QUIETEST_TAIL_DB + CLAP_TAIL_SPAN_DB * strike.shape) / DECIBELS_A_DECADE);
    let quick = CLAP_LONGEST_FALL - CLAP_QUICKENING * strike.hardness;
    let mut body: Vec<f64> = (0..count)
        .map(|place| {
            let t = place as f64 / rate;
            let mut shape: f64 = starts
                .iter()
                .filter(|start| t >= **start)
                .map(|start| {
                    ((t - start) / CLAP_RISE_SECONDS).min(1.0) * (-(t - start) / quick).exp()
                })
                .sum();
            if t >= last {
                shape += (-T60 * (t - last) / decay).exp() * tail_level;
            }
            noise.normal() * shape
        })
        .collect();
    dsp::filtered(
        &mut band_pass_pair(
            center * (1.0 + CLAP_SWEEP_LIFT * strike.sweep),
            CLAP_BAND_Q,
            rate,
        ),
        &mut body,
    );
    body
}
