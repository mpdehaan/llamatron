// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tones of Glitch Computer, in order from a square to noise. Most last many cycles before they repeat.

use llamatron_names::spec;

pub const TONE_COUNT: usize = 10;

pub static LETTERS: [&str; TONE_COUNT] = [
    spec::TONE_A,
    spec::TONE_B,
    spec::TONE_C,
    spec::TONE_D,
    spec::TONE_E,
    spec::TONE_F,
    spec::TONE_G,
    spec::TONE_H,
    spec::TONE_I,
    spec::TONE_J,
];

pub const DRIVER_COUNT: usize = TONE_COUNT + 1;

pub static DRIVERS: [&str; DRIVER_COUNT] = [
    spec::OFF,
    spec::TONE_A,
    spec::TONE_B,
    spec::TONE_C,
    spec::TONE_D,
    spec::TONE_E,
    spec::TONE_F,
    spec::TONE_G,
    spec::TONE_H,
    spec::TONE_I,
    spec::TONE_J,
];

/// A pattern of levels, and how many of them a cycle of the note lasts.
#[derive(Clone, Debug)]
pub struct Pattern {
    pub levels: Vec<f64>,
    pub steps_in_cycle: usize,
}

/// The index of a cycle, and of a step in it.
#[derive(Clone, Copy)]
struct At {
    cycle: usize,
    step: usize,
}

impl Pattern {
    fn of_cycles(cycles: usize, steps_in_cycle: usize, level_at: impl Fn(At) -> bool) -> Pattern {
        let mut levels = Vec::with_capacity(cycles * steps_in_cycle);
        for cycle in 0..cycles {
            for step in 0..steps_in_cycle {
                levels.push(level(level_at(At { cycle, step })));
            }
        }
        Pattern {
            levels,
            steps_in_cycle,
        }
    }

    pub fn cycles(&self) -> usize {
        self.levels.len() / self.steps_in_cycle
    }

    /// The level at a place in the pattern, in cycles.
    fn at_cycle(&self, cycles: f64) -> f64 {
        let step = (cycles * self.steps_in_cycle as f64) as usize;
        self.levels[step % self.levels.len()]
    }

    /// The pattern, stepping only while its driver is high. It starts over in each cycle, so that it stays on the note.
    pub fn driven_by(&self, driver: &Pattern) -> Pattern {
        let most_cycles = 128;
        let cycles = (self.cycles() * driver.cycles()).min(most_cycles);
        let mut levels = Vec::with_capacity(cycles * self.steps_in_cycle);
        for cycle in 0..cycles {
            let mut reached = 0;
            for step in 0..self.steps_in_cycle {
                let place = cycle as f64 + step as f64 / self.steps_in_cycle as f64;
                if step > 0 && driver.at_cycle(place * DRIVER_SPEED) > 0.0 {
                    reached += DRIVEN_STRIDE;
                }
                let from = cycle * self.steps_in_cycle;
                levels.push(self.levels[(from + reached) % self.levels.len()]);
            }
        }
        Pattern {
            levels,
            steps_in_cycle: self.steps_in_cycle,
        }
    }
}

/// How many steps a driven pattern takes at once, and how much faster than the note its driver runs.
const DRIVEN_STRIDE: usize = 2;
const DRIVER_SPEED: f64 = 4.0;

fn level(is_high: bool) -> f64 {
    if is_high {
        1.0
    } else {
        -1.0
    }
}

// The feedback masks of registers that go through every state they have, from standard tables (Golomb, "Shift Register
// Sequences").
const MASK_4_BITS: u32 = 0xC;
const MASK_5_BITS: u32 = 0x14;
const MASK_9_BITS: u32 = 0x110;
const MASK_17_BITS: u32 = 0x12000;
const NOISE_STEPS: usize = 16384;

/// The bits of a Galois register that starts at 1, until it repeats or there are this many.
fn register(mask: u32, most: usize) -> Vec<bool> {
    let start: u32 = 1;
    let mut state = start;
    let mut bits = Vec::new();
    loop {
        bits.push(state & 1 == 1);
        let feedback = if state & 1 == 1 { mask } else { 0 };
        state = (state >> 1) ^ feedback;
        if state == start || bits.len() == most {
            return bits;
        }
    }
}

const SQUARE_STEPS: usize = 8;
const STUMBLE_STEPS: usize = 8;
const BYTE_BITS: usize = 8;
const WORD_STEPS: usize = 10;
const GARGLE_STEPS: usize = 16;
const STATIC_STEPS: usize = 32;
const COARSE_STATIC_STEPS: usize = 24;
const HISS_STEPS: usize = 64;
const GROWL_STEPS: usize = 4;

/// Every tone's pattern, in the order of the letters.
pub fn patterns() -> Vec<Pattern> {
    let short = register(MASK_4_BITS, NOISE_STEPS);
    let middle = register(MASK_5_BITS, NOISE_STEPS);
    let long = register(MASK_9_BITS, NOISE_STEPS);
    let noise = register(MASK_17_BITS, NOISE_STEPS);
    let bit = |bits: &[bool], index: usize| bits[index % bits.len()];
    vec![
        // The square in as many steps as the stumbling squares, so that a driver reads it at as many places in a
        // cycle; in two steps, a driver's skip of two would land where it started and hold one level, heard as silence.
        Pattern::of_cycles(1, SQUARE_STEPS, |at| at.step < SQUARE_STEPS / 2),
        // A square whose second half is sometimes skipped.
        Pattern::of_cycles(middle.len(), STUMBLE_STEPS, |at| {
            let is_skipped = bit(&middle, at.cycle) && bit(&middle, at.cycle + 1);
            at.step < STUMBLE_STEPS / 2 || is_skipped
        }),
        // A square whose halves are each chopped or skipped.
        Pattern::of_cycles(long.len() / 2, STUMBLE_STEPS, |at| {
            let is_first_half = at.step < STUMBLE_STEPS / 2;
            let is_odd = bit(&long, 2 * at.cycle + usize::from(!is_first_half));
            let is_second_quarter = at.step % (STUMBLE_STEPS / 2) >= STUMBLE_STEPS / GROWL_STEPS;
            is_first_half != (is_odd && is_second_quarter)
        }),
        Pattern::of_cycles(short.len(), GROWL_STEPS, |at| {
            bit(&short, at.cycle * GROWL_STEPS + at.step)
        }),
        Pattern::of_cycles(
            short.len() * middle.len() / GARGLE_STEPS,
            GARGLE_STEPS,
            |at| {
                let index = at.cycle * GARGLE_STEPS + at.step;
                anchored(at, GARGLE_STEPS, bit(&short, index) != bit(&middle, index))
            },
        ),
        Pattern::of_cycles(
            short.len() * middle.len() / STUMBLE_STEPS,
            STUMBLE_STEPS,
            |at| {
                let index = at.cycle * STUMBLE_STEPS + at.step;
                anchored(
                    at,
                    STUMBLE_STEPS,
                    bit(&short, index) != bit(&middle, index / 2),
                )
            },
        ),
        // A byte in each cycle, between a start bit and a stop bit.
        Pattern::of_cycles(long.len(), WORD_STEPS, |at| {
            if at.step == 0 || at.step == WORD_STEPS - 1 {
                return at.step > 0;
            }
            bit(&long, at.cycle * BYTE_BITS + at.step)
        }),
        // Static that is different in each cycle for half of it.
        Pattern::of_cycles(noise.len() / STATIC_STEPS, STATIC_STEPS, |at| {
            let index = at.cycle * STATIC_STEPS + at.step;
            let is_fresh = at.step & 1 == 1;
            let fixed = bit(&middle, at.step);
            let chosen = if is_fresh { bit(&noise, index) } else { fixed };
            anchored(at, STATIC_STEPS, chosen)
        }),
        Pattern::of_cycles(
            noise.len() / COARSE_STATIC_STEPS,
            COARSE_STATIC_STEPS,
            |at| {
                let is_start = at.step < COARSE_STATIC_STEPS / STUMBLE_STEPS;
                is_start || bit(&noise, at.cycle * COARSE_STATIC_STEPS + at.step)
            },
        ),
        Pattern::of_cycles(noise.len() / HISS_STEPS, HISS_STEPS, |at| {
            bit(&noise, at.cycle * HISS_STEPS + at.step)
        }),
    ]
}

/// A level that is high for the first quarter of each cycle and low for the last, so that the ear keeps the note.
fn anchored(at: At, steps: usize, is_high: bool) -> bool {
    let quarter = steps / GROWL_STEPS;
    if at.step < quarter {
        return true;
    }
    at.step < steps - quarter && is_high
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tone_but_the_square_changes_from_cycle_to_cycle() {
        for (letter, pattern) in LETTERS.iter().zip(patterns()).skip(1) {
            let mut cycles: Vec<&[f64]> = pattern.levels.chunks(pattern.steps_in_cycle).collect();
            cycles.dedup();
            let enough = 6;
            assert!(cycles.len() >= enough, "{letter}: {}", cycles.len());
        }
    }
}
