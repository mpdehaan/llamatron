// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The waves of Glitch Saw, each as the integral of its cycle, from which a band-limited wave is differenced.

use llamatron_names::spec;

const PULSE_WIDTH: f64 = 0.25;
const PULSE_HIGH: f64 = 1.5;
const PULSE_LOW: f64 = 0.5;
const HALF_CYCLE: f64 = 0.5;
const BIT_COUNT: usize = 15;
/// The bits of a four-bit register's whole loop.
const BITS: [f64; BIT_COUNT] = [
    1.0, -1.0, -1.0, -1.0, 1.0, 1.0, 1.0, 1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, -1.0,
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Wave {
    Saw,
    Square,
    Pulse,
    Bits,
}

impl Wave {
    pub fn named(name: &str) -> Wave {
        match name {
            spec::SQUARE => Wave::Square,
            spec::PULSE => Wave::Pulse,
            spec::BITS => Wave::Bits,
            _ => Wave::Saw,
        }
    }

    /// The integral of the wave from the start of its cycle, which is 0 again at the end.
    #[inline]
    pub fn integral(self, phase: f64) -> f64 {
        match self {
            Wave::Saw => phase * phase - phase,
            Wave::Square => HALF_CYCLE - (phase - HALF_CYCLE).abs(),
            Wave::Pulse if phase < PULSE_WIDTH => PULSE_HIGH * phase,
            Wave::Pulse => PULSE_LOW * (1.0 - phase),
            Wave::Bits => bits_integral(phase),
        }
    }
}

#[inline]
fn bits_integral(phase: f64) -> f64 {
    let position = phase * BIT_COUNT as f64;
    let index = (position as usize).min(BIT_COUNT - 1);
    let mean: f64 = BIT_MEAN;
    let share = position - index as f64;
    (BIT_SUMS[index] + (BITS[index] - mean) * share) / BIT_COUNT as f64
}

const BIT_MEAN: f64 = mean_of_bits();
const BIT_SUMS: [f64; BIT_COUNT] = sums_of_bits();

const fn mean_of_bits() -> f64 {
    let mut sum = 0.0;
    let mut index = 0;
    while index < BIT_COUNT {
        sum += BITS[index];
        index += 1;
    }
    sum / BIT_COUNT as f64
}

const fn sums_of_bits() -> [f64; BIT_COUNT] {
    let mut sums = [0.0; BIT_COUNT];
    let mut index = 1;
    while index < BIT_COUNT {
        sums[index] = sums[index - 1] + BITS[index - 1] - BIT_MEAN;
        index += 1;
    }
    sums
}

/// A wave whose cycle is multiplied by `fold_over` and starts over with the note's.
#[derive(Clone, Copy)]
pub struct FoldedWave {
    wave: Wave,
    fold_over: f64,
    whole: f64,
}

impl FoldedWave {
    pub fn new(wave: Wave, fold_over: f64) -> FoldedWave {
        FoldedWave {
            wave,
            fold_over,
            whole: wave.integral(fold_over.fract()) / fold_over,
        }
    }

    #[inline]
    fn integral(&self, position: f64) -> f64 {
        let cycles = position.floor();
        let phase = position - cycles;
        cycles * self.whole + self.wave.integral((phase * self.fold_over).fract()) / self.fold_over
    }

    /// The wave's average from one position to another, in cycles of the note, without its offset.
    #[inline]
    pub fn average(&self, from: f64, to: f64) -> f64 {
        let distance = to - from;
        (self.integral(to) - self.integral(from)) / distance - self.whole
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_wave_has_no_offset() {
        for wave in [Wave::Saw, Wave::Square, Wave::Pulse, Wave::Bits] {
            let nearly_none = 1e-9;
            assert!(wave.integral(0.0).abs() < nearly_none);
            assert!(wave.integral(1.0 - nearly_none).abs() < 2.0 * nearly_none);
        }
    }
}
