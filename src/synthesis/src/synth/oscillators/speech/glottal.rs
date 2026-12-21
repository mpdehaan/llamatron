// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Computer's voice sources as band-limited tables: the LF glottal pulse's derivative at a dozen values of Rd, from
//! pressed to breathy, with each one's glottal flow, which breath is shaped by, and a saw, which the Saw and the
//! Pulse are read from (`../llamatron_designs/notes/synthesis/SPEECH.md` 5.1 and 5.3).
//!
//! The LF model from Rd: G. Fant, "The LF-model revisited", STL-QPSR 36(2-3), 1995, as Pink Trombone (Neil Thapen) and
//! the Faust libraries' `pinktrombone.lib` hold it (MIT); the area balance is solved here by bisection, and the pulse is
//! made band-limited by the program's tables.

use std::f64::consts::PI;

use crate::synth::oscillators::tables::{cycle_tables, Tables, TABLE_SIZE};

/// Rd's ends: pressed, bright, at 0.5; breathy and dark at 2.7; and how many pulses stand between them.
pub(super) const PRESSED_RD: f64 = 0.5;
pub(super) const BREATHY_RD: f64 = 2.7;
pub(super) const RD_STEPS: usize = 12;
/// The LF model's fits of Ra, Rk and Rg to Rd (Fant 1995).
const RA_FROM_RD: (f64, f64) = (-0.01, 0.048);
const RK_FROM_RD: (f64, f64) = (0.224, 0.118);
const RG_QUARTER: f64 = 4.0;
const RG_SHAPE: (f64, f64) = (0.5, 1.2);
const RG_FROM_RD: f64 = 0.11;
/// Where the bisection looks for the open phase's growth, and how many halvings it takes.
const GROWTH_LIMITS: (f64, f64) = (-200.0, 200.0);
const HALVINGS: usize = 80;

/// The voice sources' tables, built when the instrument is compiled.
pub(crate) struct GlottalSource {
    /// The pulse's derivative at each step of Rd, pressed first, band-limited for each octave.
    pub(super) pulses: Vec<Tables>,
    /// Each pulse's glottal flow through its period, from 0 (closed) to 1 (most open).
    pub(super) flows: Vec<Vec<f32>>,
    pub(super) saw: Tables,
}

impl GlottalSource {
    pub(crate) fn new(rate: f64) -> GlottalSource {
        let shapes: Vec<Vec<f64>> = (0..RD_STEPS).map(|step| lf_cycle(rd_of(step))).collect();
        let pulses = shapes.iter().map(|cycle| cycle_tables(cycle, rate)).collect();
        let flows = shapes.iter().map(|cycle| flow_of(cycle)).collect();
        let ramp: Vec<f64> =
            (0..TABLE_SIZE).map(|at| 2.0 * at as f64 / TABLE_SIZE as f64 - 1.0).collect();
        GlottalSource { pulses, flows, saw: cycle_tables(&ramp, rate) }
    }
}

/// The Rd of a step, evenly from pressed to breathy.
pub(super) fn rd_of(step: usize) -> f64 {
    PRESSED_RD + (BREATHY_RD - PRESSED_RD) * step as f64 / (RD_STEPS - 1) as f64
}

/// The LF model's times for an Rd, as shares of the period: the peak of flow, the main excitation, and the return
/// phase's time constant.
#[derive(Clone, Copy, Debug)]
struct LfTimes {
    peak: f64,
    excitation: f64,
    return_constant: f64,
}

impl LfTimes {
    fn of(rd: f64) -> LfTimes {
        let ra = RA_FROM_RD.0 + RA_FROM_RD.1 * rd;
        let rk = RK_FROM_RD.0 + RK_FROM_RD.1 * rd;
        let shape = RG_SHAPE.0 + RG_SHAPE.1 * rk;
        let rg = (rk / RG_QUARTER) * shape / (RG_FROM_RD * rd - ra * shape);
        let peak = 1.0 / (2.0 * rg);
        LfTimes { peak, excitation: peak * (1.0 + rk), return_constant: ra }
    }
}

/// One period of the LF pulse's derivative, its negative peak at the main excitation -1, sampled at the table's size:
/// the open phase `E0 exp(alpha t) sin(pi t / Tp)`, its growth alpha solved so that the period's flow returns to
/// none, and the exponential return phase.
pub(super) fn lf_cycle(rd: f64) -> Vec<f64> {
    let times = LfTimes::of(rd);
    let epsilon = 1.0 / times.return_constant;
    let shift = (-epsilon * (1.0 - times.excitation)).exp();
    let delta = 1.0 - shift;
    let returned = (shift * (1.0 - times.excitation) - delta / epsilon) / delta;
    let growth = solved_growth(times, returned);
    let w = PI / times.peak;
    let scale = -1.0 / ((w * times.excitation).sin() * (growth * times.excitation).exp());
    (0..TABLE_SIZE)
        .map(|at| {
            let t = at as f64 / TABLE_SIZE as f64;
            if t <= times.excitation {
                scale * (growth * t).exp() * (w * t).sin()
            } else {
                (shift - (-epsilon * (t - times.excitation)).exp()) / delta
            }
        })
        .collect()
}

/// The open phase's area, scaled so that the pulse reaches -1 at its main excitation, at a growth: in closed form,
/// divided through by the growth's exponential at the excitation so that it never overflows.
fn open_area(times: LfTimes, growth: f64) -> f64 {
    let w = PI / times.peak;
    let (sine, cosine) = (w * times.excitation).sin_cos();
    let grown = (growth * sine - w * cosine) + w * (-growth * times.excitation).exp();
    -grown / ((growth * growth + w * w) * sine)
}

/// The open phase's growth that balances the return phase's area, by bisection: the open area falls as the growth
/// rises.
fn solved_growth(times: LfTimes, returned: f64) -> f64 {
    let (mut low, mut high) = GROWTH_LIMITS;
    for _ in 0..HALVINGS {
        let middle = (low + high) / 2.0;
        if open_area(times, middle) + returned > 0.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
    (low + high) / 2.0
}

/// A pulse's glottal flow, its running sum through the period, from 0 at its least to 1 at its most.
fn flow_of(cycle: &[f64]) -> Vec<f32> {
    let mut sum = 0.0;
    let running: Vec<f64> = cycle
        .iter()
        .map(|value| {
            sum += value;
            sum
        })
        .collect();
    let least = running.iter().copied().fold(f64::INFINITY, f64::min);
    let most = running.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let span = (most - least).max(f64::EPSILON);
    running.iter().map(|value| ((value - least) / span) as f32).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every pulse from pressed to breathy closes its flow: its period's sum is none, and its negative peak -1 at the
    /// main excitation, within a share the table's samples may fall either side of it.
    #[test]
    fn every_lf_pulse_returns_its_flow_to_none_and_peaks_at_minus_one() {
        let balanced = 1e-2;
        for step in 0..RD_STEPS {
            let cycle = lf_cycle(rd_of(step));
            let mean = cycle.iter().sum::<f64>() / cycle.len() as f64;
            let lowest = cycle.iter().copied().fold(f64::INFINITY, f64::min);
            assert!(mean.abs() < balanced, "Rd {}: mean {mean}", rd_of(step));
            assert!((lowest + 1.0).abs() < balanced, "Rd {}: lowest {lowest}", rd_of(step));
        }
    }

    #[test]
    fn a_breathier_pulse_opens_longer() {
        let (pressed, breathy) = (LfTimes::of(PRESSED_RD), LfTimes::of(BREATHY_RD));
        assert!(breathy.excitation > pressed.excitation);
        assert!(breathy.return_constant > pressed.return_constant);
    }
}
