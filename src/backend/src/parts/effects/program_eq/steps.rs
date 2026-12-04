// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Program EQ's frequency steps: each step's word in the set file, its hertz, and for the low steps the capacitor
//! that the low section's boost works through.

use super::names;

/// A low frequency step: its word, and the low boost's capacitor in farads (the low cut's is a thirtieth of it).
pub(super) struct LowStep {
    pub(super) word: &'static str,
    pub(super) capacitor: f64,
}

/// A high or shelf frequency step: its word and its hertz.
pub(super) struct HighStep {
    pub(super) word: &'static str,
    pub(super) hertz: f64,
}

/// The low steps. The classic steps' capacitors are the circuit's own; the steps between them take a capacitor of
/// 33 microfarad-hertz divided by their hertz, as the classic 30, 60 and 100 Hz steps nearly do.
pub(super) const LOW_STEPS: [LowStep; 7] = [
    LowStep {
        word: names::HZ_20,
        capacitor: 2.2e-6,
    },
    LowStep {
        word: names::HZ_30,
        capacitor: 1.1e-6,
    },
    LowStep {
        word: names::HZ_45,
        capacitor: 7.4e-7,
    },
    LowStep {
        word: names::HZ_60,
        capacitor: 5.6e-7,
    },
    LowStep {
        word: names::HZ_80,
        capacitor: 4.2e-7,
    },
    LowStep {
        word: names::HZ_100,
        capacitor: 3.3e-7,
    },
    LowStep {
        word: names::HZ_150,
        capacitor: 2.2e-7,
    },
];

pub(super) const HIGH_STEPS: [HighStep; 10] = [
    HighStep {
        word: names::KHZ_2,
        hertz: 2_000.0,
    },
    HighStep {
        word: names::KHZ_3,
        hertz: 3_000.0,
    },
    HighStep {
        word: names::KHZ_4,
        hertz: 4_000.0,
    },
    HighStep {
        word: names::KHZ_5,
        hertz: 5_000.0,
    },
    HighStep {
        word: names::KHZ_6_5,
        hertz: 6_500.0,
    },
    HighStep {
        word: names::KHZ_8,
        hertz: 8_000.0,
    },
    HighStep {
        word: names::KHZ_10,
        hertz: 10_000.0,
    },
    HighStep {
        word: names::KHZ_12,
        hertz: 12_000.0,
    },
    HighStep {
        word: names::KHZ_16,
        hertz: 16_000.0,
    },
    HighStep {
        word: names::KHZ_20,
        hertz: 20_000.0,
    },
];

pub(super) const SHELF_STEPS: [HighStep; 5] = [
    HighStep {
        word: names::KHZ_5,
        hertz: 5_000.0,
    },
    HighStep {
        word: names::KHZ_7_5,
        hertz: 7_500.0,
    },
    HighStep {
        word: names::KHZ_10,
        hertz: 10_000.0,
    },
    HighStep {
        word: names::KHZ_15,
        hertz: 15_000.0,
    },
    HighStep {
        word: names::KHZ_20,
        hertz: 20_000.0,
    },
];

/// Where each setting starts: 60 Hz and 8 kHz in the middle of their steps, and the shelf at 20 kHz, past where it
/// takes anything away that is heard.
pub(super) const LOW_START: &str = names::HZ_60;
pub(super) const HIGH_START: &str = names::KHZ_8;
pub(super) const SHELF_START: &str = names::KHZ_20;

/// The low step of a word, else the one it starts on.
pub(super) fn low_step(word: &str) -> &'static LowStep {
    let found = low_named(word).or(low_named(LOW_START));
    found.unwrap_or(&LOW_STEPS[0])
}

fn low_named(word: &str) -> Option<&'static LowStep> {
    LOW_STEPS.iter().find(|step| step.word == word)
}

/// The hertz of a word among some steps, else of the step it starts on.
pub(super) fn hertz_of(steps: &[HighStep], word: &str, start: &str) -> f64 {
    let found = high_named(steps, word).or(high_named(steps, start));
    found.map_or(0.0, |step| step.hertz)
}

fn high_named<'a>(steps: &'a [HighStep], word: &str) -> Option<&'a HighStep> {
    steps.iter().find(|step| step.word == word)
}
