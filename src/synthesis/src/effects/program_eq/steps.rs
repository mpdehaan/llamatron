// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Program EQ's frequency steps, and the capacitor its low section's boost works through at each low frequency.

use crate::effects::frequency_steps::FrequencySteps;

/// The low steps, 60 Hz by default in the middle of them.
pub(super) const LOW_STEPS: FrequencySteps =
    FrequencySteps { hertz: &[20, 30, 45, 60, 80, 100, 150], start: 60 };

/// The low boost's capacitor at each low step, in farads, the low cut's being a thirtieth of it. The 20, 30, 60
/// and 100 Hz steps' are the circuit's own; the steps between them take 33 microfarad-hertz over their hertz, as the
/// 30, 60 and 100 Hz steps nearly do.
const LOW_CAPACITORS: [f64; 7] = [2.2e-6, 1.1e-6, 7.4e-7, 5.6e-7, 4.2e-7, 3.3e-7, 2.2e-7];

/// The high boost's steps, 8 kHz by default in the middle of them.
pub(super) const HIGH_STEPS: FrequencySteps = FrequencySteps {
    hertz: &[2_000, 3_000, 4_000, 5_000, 6_500, 8_000, 10_000, 12_000, 16_000, 20_000],
    start: 8_000,
};

/// The high cut's shelf steps, 20 kHz by default, past where it takes anything away that is heard.
pub(super) const SHELF_STEPS: FrequencySteps =
    FrequencySteps { hertz: &[5_000, 7_500, 10_000, 15_000, 20_000], start: 20_000 };

/// The low boost's capacitor at some hertz across the low steps: the steps' own at a step, and between two steps
/// evenly in the logs of both, so that a swept low frequency moves smoothly from one step's capacitor to the next.
pub(super) fn low_capacitor_at(hertz: f64) -> f64 {
    let steps = LOW_STEPS.hertz;
    let above = steps.iter().position(|step| *step as f64 >= hertz).unwrap_or(steps.len() - 1);
    let below = above.saturating_sub(1);
    if above == below {
        return LOW_CAPACITORS[above];
    }
    let (below_hertz, above_hertz) = (steps[below] as f64, steps[above] as f64);
    let share = ((hertz / below_hertz).ln() / (above_hertz / below_hertz).ln()).clamp(0.0, 1.0);
    let (lower, upper) = (LOW_CAPACITORS[below].ln(), LOW_CAPACITORS[above].ln());
    (lower + (upper - lower) * share).exp()
}
