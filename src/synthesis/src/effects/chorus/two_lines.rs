// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Slow circuit, a two-line chorus swept slowly: the dry sound, full range, on
//! both sides, and on each side a copy from its own 256-stage line, the two lines' clocks swept by one triangle, the
//! second inverted, so that one copy's delay grows while the other's shrinks.
//!
//! Each line's clock period follows the triangle, so its delay does too and its detune is steady, flat for one half of
//! the sweep and sharp for the other, about 6.5 cents at 0.513 Hz between 1.66 and 5.35 ms. A four-pole Butterworth
//! low-pass at 10 kHz and a one-pole at 7.2 kHz come before the lines, and another four-pole after each, so the copies
//! sit darker than the dry sound, which passes no filter. No compander: the lines hiss while the sound plays. Each
//! side is the dry sound and its copy 1.6 dB above it, as the output mixers' resistors weigh them.

use super::settings::ChorusEffect;
use super::sound::{CONTROL_SAMPLES, LONGEST_SECONDS, SETTING_GLIDE_SECONDS};
use crate::dsp::clocked_line::{
    ClockedLine, LineDesign, LineInput, LineTiming, LowPassCascade, LowPassSection,
};
use crate::dsp::edited_filter::EditedFilter;
use crate::dsp::resample::StereoPair;
use crate::dsp::smoother::Smoother;
use crate::dsp::BUTTERWORTH_FOUR_Q;

/// How many lines the circuit has.
const LINES: usize = 2;
/// The shortest and longest delay the sweep reaches at the circuit's own depth, in seconds, and the sweep's rate at
/// its own speed, in hertz.
const SHORTEST_SECONDS: f64 = 0.001_66;
const LONGEST_DELAY_SECONDS: f64 = 0.005_35;
const SWEEP_HERTZ: f64 = 0.513;
/// Where the sweep starts in its cycle: at its middle, rising.
const START_PHASE: f64 = 0.25;
/// The triangle's peak, half its cycle in, and how far it moves a cycle: from -1 to 1 and back, four times one.
const HALF_CYCLE: f64 = 0.5;
const TRIANGLE_SLOPE: f64 = 4.0;
/// The shortest a clock's period may become as a share of its middle, however deep the sweep is set.
const SHORTEST_PERIOD_SHARE: f64 = 0.2;
/// The corner of both four-pole low-passes and of the one-pole at each line's input, in hertz.
const CORNER_HERTZ: f64 = 10_000.0;
const LINE_INPUT_HERTZ: f64 = 7_200.0;
const FOUR_POLES: [LowPassSection; 2] = [
    LowPassSection { hertz: CORNER_HERTZ, quality: Some(BUTTERWORTH_FOUR_Q[0]) },
    LowPassSection { hertz: CORNER_HERTZ, quality: Some(BUTTERWORTH_FOUR_Q[1]) },
];
const INPUT: &[LowPassSection] =
    &[FOUR_POLES[0], FOUR_POLES[1], LowPassSection { hertz: LINE_INPUT_HERTZ, quality: None }];
/// Each line: its chip's stages, its output filter and its hiss.
const LINE: LineDesign = LineDesign { stages: 256.0, output: &FOUR_POLES, hiss: 0.14 };
/// The copy's weight against the dry sound, 47 kΩ over 39 kΩ in the output mixers; and the level both are brought to,
/// so that a held saw chord at the defaults comes out as loud as it goes in.
const COPY_WEIGHT: f64 = 47.0 / 39.0;
const LEVEL: f64 = 0.62;
/// How much of the dry sound each side holds.
pub(super) const DRY_SHARE: f64 = LEVEL;

/// The triangle that sweeps both clocks: its place in its cycle, and its rate in cycles a control step.
#[derive(Clone, Copy, Debug)]
struct TriangleSweep {
    phase: f64,
    step: f64,
}

impl TriangleSweep {
    /// The next control step's value, from -1 at the cycle's start to 1 at its middle.
    fn advance(&mut self) -> f64 {
        self.phase = (self.phase + self.step).fract();
        1.0 - TRIANGLE_SLOPE * (self.phase - HALF_CYCLE).abs()
    }
}

pub(super) struct TwoLines {
    input: LineInput,
    lines: [ClockedLine; LINES],
    sweep: TriangleSweep,
    /// The clocks' ticks a sample at the sweep's middle, and how far the sweep moves a clock's period either way, as a
    /// share of it, at the circuit's own depth.
    middle_ticks: f64,
    swing: f64,
    depth: Smoother,
    age: Smoother,
    until_moved: usize,
}

impl TwoLines {
    /// The Slow circuit from the chorus's object, at a sample rate.
    pub(super) fn new(effect: &ChorusEffect, rate: f64) -> TwoLines {
        let control_rate = rate / CONTROL_SAMPLES as f64;
        let tone = effect.tone_factor();
        let longest = (LONGEST_SECONDS * rate).ceil() as usize;
        let middle_seconds = (SHORTEST_SECONDS + LONGEST_DELAY_SECONDS) / 2.0;
        let middle_ticks = LINE.stored() / (middle_seconds * rate);
        let timing = LineTiming { rate, control_samples: CONTROL_SAMPLES, longest };
        let line = || ClockedLine::new(&LINE, middle_ticks, tone, timing);
        TwoLines {
            input: LineInput::new(
                EditedFilter::new(LowPassCascade::new(INPUT, tone, rate), rate),
                longest,
            ),
            lines: [line(), line()],
            sweep: TriangleSweep {
                phase: START_PHASE,
                step: SWEEP_HERTZ * effect.speed_factor() / control_rate,
            },
            middle_ticks,
            swing: (LONGEST_DELAY_SECONDS - SHORTEST_SECONDS)
                / (LONGEST_DELAY_SECONDS + SHORTEST_SECONDS),
            depth: Smoother::at(effect.depth_factor(), SETTING_GLIDE_SECONDS, control_rate),
            age: Smoother::at(effect.age_factor(), SETTING_GLIDE_SECONDS, control_rate),
            until_moved: 0,
        }
    }

    /// Draw each line's own spread, wander, lean and hiss for an instrument.
    pub(super) fn seed(&mut self, number: u64) {
        for (place, line) in self.lines.iter_mut().enumerate() {
            line.seed(number * LINES as u64 + place as u64);
        }
    }

    pub(super) fn reset(&mut self) {
        self.input.reset();
        self.lines.iter_mut().for_each(ClockedLine::reset);
    }

    /// Go on from the circuit an edit replaces: its memory, lines and sweep where they stand, its depth and age gliding
    /// from where the other's stood.
    pub(super) fn carry(&mut self, from: &mut TwoLines) {
        self.input.carry(&mut from.input);
        for (line, old) in self.lines.iter_mut().zip(from.lines.iter_mut()) {
            line.carry(old);
        }
        self.sweep.phase = from.sweep.phase;
        self.depth.carry(&from.depth);
        self.age.carry(&from.age);
        self.until_moved = from.until_moved;
    }

    /// Set both clocks for the next control step: the first's period following the triangle, the second's its inverse.
    fn move_lines(&mut self) {
        self.until_moved = CONTROL_SAMPLES;
        self.depth.advance();
        self.age.advance();
        let swept = self.sweep.advance() * self.swing * self.depth.value();
        let age = self.age.value();
        for (line, sign) in self.lines.iter_mut().zip([1.0, -1.0]) {
            let period = (1.0 + sign * swept).max(SHORTEST_PERIOD_SHARE);
            line.clock_at(self.middle_ticks / period, age);
        }
    }

    /// Move the lines on by a control step at once, and give the delays they then read at, in samples.
    pub(super) fn step_delays(&mut self) -> [f64; LINES] {
        self.move_lines();
        self.lines.each_mut().map(ClockedLine::step_delay)
    }

    /// The delays each line reads at now, in samples.
    #[cfg(test)]
    pub(super) fn delays(&self) -> [f64; LINES] {
        std::array::from_fn(|line| self.lines[line].delay())
    }

    /// One sample's copies: the sides' mono sum into the memory, the first line's copy on the left and the second's on
    /// the right, each weighed against the dry sound.
    #[inline]
    pub(super) fn process(&mut self, input: StereoPair) -> StereoPair {
        if self.until_moved == 0 {
            self.move_lines();
        }
        self.until_moved -= 1;
        let mono = (input.left + input.right) / 2.0;
        self.input.push(mono);
        let age = self.age.value();
        let [first, second] = &mut self.lines;
        let level = COPY_WEIGHT * LEVEL;
        StereoPair {
            left: first.process(&self.input, mono, age) * level,
            right: second.process(&self.input, mono, age) * level,
        }
    }
}
