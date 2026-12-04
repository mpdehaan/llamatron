// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Program EQ's frequency steps, and the capacitor its low section's boost works through at each low frequency.

use llamatron_names::frequency_words as words;
use llamatron_strings::synths;

use crate::parts::effects::frequency_steps::FrequencySteps;

/// The low steps, 60 Hz by default in the middle of them.
pub(super) const LOW_STEPS: FrequencySteps = FrequencySteps {
    words: &[
        words::HZ_20,
        words::HZ_30,
        words::HZ_45,
        words::HZ_60,
        words::HZ_80,
        words::HZ_100,
        words::HZ_150,
    ],
    shown: &[
        synths::MSG_20_HZ,
        synths::MSG_30_HZ,
        synths::MSG_45_HZ,
        synths::MSG_60_HZ,
        synths::MSG_80_HZ,
        synths::MSG_100_HZ,
        synths::MSG_150_HZ,
    ],
    hertz: &[20.0, 30.0, 45.0, 60.0, 80.0, 100.0, 150.0],
    start: words::HZ_60,
};

/// The low boost's capacitor at each low step, in farads, the low cut's being a thirtieth of it. The classic steps'
/// are the circuit's own; the steps between them take 33 microfarad-hertz over their hertz, as the classic 30, 60 and
/// 100 Hz steps nearly do.
const LOW_CAPACITORS: [f64; 7] = [2.2e-6, 1.1e-6, 7.4e-7, 5.6e-7, 4.2e-7, 3.3e-7, 2.2e-7];

/// The high boost's steps, 8 kHz by default in the middle of them.
pub(super) const HIGH_STEPS: FrequencySteps = FrequencySteps {
    words: &[
        words::KHZ_2,
        words::KHZ_3,
        words::KHZ_4,
        words::KHZ_5,
        words::KHZ_6_5,
        words::KHZ_8,
        words::KHZ_10,
        words::KHZ_12,
        words::KHZ_16,
        words::KHZ_20,
    ],
    shown: &[
        synths::MSG_2_KHZ,
        synths::MSG_3_KHZ,
        synths::MSG_4_KHZ,
        synths::MSG_5_KHZ,
        synths::MSG_6_5_KHZ,
        synths::MSG_8_KHZ,
        synths::MSG_10_KHZ,
        synths::MSG_12_KHZ,
        synths::MSG_16_KHZ,
        synths::MSG_20_KHZ,
    ],
    hertz: &[
        2_000.0, 3_000.0, 4_000.0, 5_000.0, 6_500.0, 8_000.0, 10_000.0, 12_000.0, 16_000.0,
        20_000.0,
    ],
    start: words::KHZ_8,
};

/// The high cut's shelf steps, 20 kHz by default, past where it takes anything away that is heard.
pub(super) const SHELF_STEPS: FrequencySteps = FrequencySteps {
    words: &[
        words::KHZ_5,
        words::KHZ_7_5,
        words::KHZ_10,
        words::KHZ_15,
        words::KHZ_20,
    ],
    shown: &[
        synths::MSG_5_KHZ,
        synths::MSG_7_5_KHZ,
        synths::MSG_10_KHZ,
        synths::MSG_15_KHZ,
        synths::MSG_20_KHZ,
    ],
    hertz: &[5_000.0, 7_500.0, 10_000.0, 15_000.0, 20_000.0],
    start: words::KHZ_20,
};

/// The low boost's capacitor at some hertz across the low steps: the steps' own at a step, and between two steps
/// evenly in the logs of both, so that a swept low frequency moves smoothly from one step's capacitor to the next.
pub(super) fn low_capacitor_at(hertz: f64) -> f64 {
    let steps = LOW_STEPS.hertz;
    let above = steps
        .iter()
        .position(|step| *step >= hertz)
        .unwrap_or(steps.len() - 1);
    let below = above.saturating_sub(1);
    if above == below {
        return LOW_CAPACITORS[above];
    }
    let share = ((hertz / steps[below]).ln() / (steps[above] / steps[below]).ln()).clamp(0.0, 1.0);
    let (lower, upper) = (LOW_CAPACITORS[below].ln(), LOW_CAPACITORS[above].ln());
    (lower + (upper - lower) * share).exp()
}
