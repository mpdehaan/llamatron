// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The handheld chip's noise: its shift register, and the clocks it can run at.
//!
//! After SameBoy's (Core/apu.c, `lfsr_feedback`), Lior Halphon, MIT, as
//! ../llamatron_designs/notes/synthesis/CHIP_TABLES.md, 5.6, records it. The implementation is our own.

use crate::dsp::OCTAVE;
use crate::synth::oscillators::chip::NoiseLength;

/// The bits the register feeds back into: its top one, and in the short noise its seventh as well.
const LONG_FEEDBACK: u16 = 0x4000;
const SHORT_FEEDBACK: u16 = 0x4040;
/// The noise's clock is this over a divisor, one of eight, the first a half, halved up to thirteen times.
const DIVIDED_CLOCK: f64 = 262_144.0;
const DIVISORS: [f64; 8] = [0.5, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
const HALVINGS: i32 = 13;

/// The chip's noise register, empty as a note is struck.
#[derive(Clone, Copy, Default)]
pub(crate) struct ChipRegister(u16);

impl ChipRegister {
    #[inline]
    pub(super) fn shift(&mut self, feedback: u16) {
        let is_fed = (self.0 ^ (self.0 >> 1)) & 1 == 0;
        self.0 = (self.0 >> 1) & !feedback;
        if is_fed {
            self.0 |= feedback;
        }
    }

    #[inline]
    pub(super) fn level(self) -> f64 {
        if self.0 & 1 == 1 {
            1.0
        } else {
            -1.0
        }
    }
}

/// The bits a length of noise feeds back into.
pub(super) fn feedback(length: NoiseLength) -> u16 {
    match length {
        NoiseLength::Long => LONG_FEEDBACK,
        NoiseLength::Short => SHORT_FEEDBACK,
    }
}

/// Every clock the chip's noise runs at, in shifts a second, slowest first.
pub(super) fn clocks() -> Vec<f64> {
    let mut clocks: Vec<f64> = (0..=HALVINGS)
        .flat_map(|halving| {
            DIVISORS.map(|divisor| DIVIDED_CLOCK / (divisor * OCTAVE.powi(halving)))
        })
        .collect();
    clocks.sort_by(f64::total_cmp);
    clocks.dedup();
    clocks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_long_noise_repeats_after_32767_shifts_and_the_short_after_127() {
        let (long_period, short_period) = (32_767, 127);
        for (length, period) in
            [(NoiseLength::Long, long_period), (NoiseLength::Short, short_period)]
        {
            let mut register = ChipRegister::default();
            let mut levels = Vec::new();
            // The register's own start is no part of the loop until its fed-back bits have reached its end.
            let (settled, loops) = (32, 2);
            for _ in 0..settled + loops * period {
                register.shift(feedback(length));
                levels.push(register.level());
            }
            let (first, second) = levels[settled..].split_at(period);
            assert_eq!(first, second, "{length:?}");
            let shorter = (1..period).find(|by| first[..period - by] == first[*by..]);
            assert_eq!(shorter.filter(|by| period % by == 0), None, "{length:?}");
        }
    }

    #[test]
    fn the_noise_runs_from_under_five_shifts_a_second_to_524288() {
        let clocks = clocks();
        let (slowest, fastest, near) = (4.57, 524_288.0, 0.01);
        assert!((clocks[0] - slowest).abs() < near, "{}", clocks[0]);
        assert_eq!(clocks[clocks.len() - 1], fastest);
    }
}
