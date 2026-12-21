// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Grain: holds a sound for a number of steps in each cycle of the note, so that what it adds is in tune.

use llamatron_core::editing::kinds::listed_number::ListedNumberKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::shown;

use super::text;
use crate::constants::spec;
use crate::declared;
use crate::dsp::blep::{next_sample, this_sample};

pub(crate) const CHOICE_COUNT: usize = 4;

/// The steps a cycle of the finest grain, which a set saved with a finer one opens with.
pub const FINEST: i64 = 8;

/// The grain's steps a cycle, none first, each after it half as many as the one before.
static CHOICES: [i64; CHOICE_COUNT] = [0, FINEST, FINEST / 2, FINEST / 4];

/// The Grain of every type that offers it, starting on none.
pub(crate) static GRAIN: Setting<ListedNumberKind> =
    declared::steps(spec::GRAIN, text::MSG_GRAIN, &CHOICES, shown::count);

#[derive(Clone, Copy, Default)]
pub(crate) struct GrainState {
    phase: f64,
    last_input: f64,
    level: f64,
    correction: f64,
}

/// The index of a Grain among the choices, the first where it is none of them.
pub(crate) fn choice_of(grain: i64) -> usize {
    let found = CHOICES.iter().position(|choice| *choice == grain);
    found.unwrap_or(0)
}

/// Steps through a list of choices by a share of its length, and stops at its ends.
pub(crate) fn moved_choice(index: usize, share: f64, count: usize) -> usize {
    let last = (count - 1) as f64;
    (index as f64 + share * last).round().clamp(0.0, last) as usize
}

impl GrainState {
    /// `cycle_step` is how much of the note's cycle passes in a sample. A grain whose steps are shorter than a sample
    /// takes a step every sample, reading the input where the step fell, so that every choice but none holds the sound.
    #[inline]
    pub(crate) fn process(&mut self, input: f64, choice: usize, cycle_step: f64) -> f64 {
        let step = cycle_step * CHOICES[choice] as f64;
        if choice == 0 {
            self.level = input;
            self.last_input = input;
            self.correction = 0.0;
            return input;
        }
        let mut out = self.level + self.correction;
        self.correction = 0.0;
        self.phase += step;
        if self.phase >= 1.0 {
            self.phase -= self.phase.floor();
            // The fraction of a sample since the step, at which the input is read between its two samples.
            let since = (self.phase / step).min(1.0);
            let read = input + (self.last_input - input) * since;
            let jump = read - self.level;
            out += jump * this_sample(since);
            self.correction = jump * next_sample(since);
            self.level = read;
        }
        self.last_input = input;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{RATE, TENTH_SECOND};

    #[test]
    fn a_coarse_grain_holds_a_sine_still_and_off_leaves_it() {
        let hertz = 100.0;
        let coarsest = CHOICE_COUNT - 1;
        let step = hertz / RATE;
        let mut grain = GrainState::default();
        let mut still = 0;
        let mut last = 0.0;
        for sample in 0..TENTH_SECOND {
            let sine = crate::dsp::blep::sine(sample as f64 * step);
            assert_eq!(GrainState::default().process(sine, 0, step), sine);
            let out = grain.process(sine, coarsest, step);
            if out == last {
                still += 1;
            }
            last = out;
        }
        let most_of_them = 0.8;
        assert!(still as f64 > most_of_them * TENTH_SECOND as f64, "{still}");
    }
}
