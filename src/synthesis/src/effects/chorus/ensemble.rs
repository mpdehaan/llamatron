// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Ensemble circuit, a three-line ensemble: three lines a third
//! of a cycle apart, each swept by a slow drift near 0.6 Hz and a shimmer near 6 Hz, mixed to the two sides with no dry
//! sound.
//!
//! Each sweep is a capacitor's charging curve (a quick rise that flattens, then a drop), rounded by the large capacitor
//! before the line's clock, so that a line's detune is lopsided over its cycle; the phases are only roughly thirds and
//! the sizes differ a little, as filter networks that make such phases leave them. A two-pole low-pass at
//! 8.5 kHz comes before the memory and one at 7 kHz after each line. Its lines are read heads the sweeps move, not
//! clocked lines.

use super::settings::ChorusEffect;
use super::sound::{CONTROL_SAMPLES, LONGEST_SECONDS, SETTING_GLIDE_SECONDS};
use crate::dsp::clocked_line::{LineInput, LowPassCascade, LowPassSection};
use crate::dsp::edited_filter::EditedFilter;
use crate::dsp::hiss::Hiss;
use crate::dsp::resample::StereoPair;
use crate::dsp::smoother::Smoother;
use crate::dsp::Random;

/// How many lines the Ensemble has.
pub(super) const LINES: usize = 3;
/// The middle of each line's delay, in seconds, and how far its slow and its fast sweep move it either way at the
/// circuit's own depth.
const CENTER_SECONDS: f64 = 0.004;
const SLOW_SWING_SECONDS: f64 = 0.0005;
const FAST_SWING_SECONDS: f64 = 0.0002;
/// The slow drift's rate and the shimmer's, in hertz, at the circuit's own speed.
const SLOW_HERTZ: f64 = 0.62;
const FAST_HERTZ: f64 = 6.1;
/// Where each line's sweeps start in their cycles: roughly thirds, as networks of filters make them.
const SLOW_PHASES: [f64; LINES] = [0.0, 0.31, 0.69];
const FAST_PHASES: [f64; LINES] = [0.0, 0.35, 0.64];
/// How large each line's sweeps are against the circuit's: the phase networks leave them unequal.
const SIZES: [f64; LINES] = [1.0, 0.88, 1.1];
/// How far a line's middle delay strays from the circuit's, a share either way, drawn for the instrument, at the
/// circuit's own age.
const CENTER_SPREAD: f64 = 0.02;
/// The charging curve: the share of its cycle spent rising, and its time constant as a share of the rise.
const RISE_SHARE: f64 = 0.75;
const CHARGE_SHARE: f64 = 0.35;
/// How many times a sweep's rate the capacitor before the clock rounds it at.
const ROUNDING_MULTIPLE: f64 = 3.0;
/// The low-passes before the memory and after each line, in hertz, with their Qs.
const INPUT: &[LowPassSection] = &[LowPassSection { hertz: 8_500.0, quality: Some(1.3) }];
const OUTPUT: &[LowPassSection] = &[LowPassSection { hertz: 7_000.0, quality: Some(1.1) }];
/// How loud each line hisses, as a share of the tape's loudest hiss.
const HISS_AMOUNT: f64 = 0.12;
/// How each side mixes the lines: its own outer line and the middle line, shared, somewhat softer, so that the sides
/// are about half alike; and what keeps each side as loud as what comes in, the lines' sum brought to one line's level
/// and made up by the 1.8 dB a held saw chord at full Mix measured lost, as the lines sweep apart and their filters
/// darken them.
const MIDDLE_SHARE: f64 = 0.7;
const MAKE_UP: f64 = 1.226;
const SIDE_LEVEL: f64 = MAKE_UP / (1.0 + MIDDLE_SHARE);
const SEED: u64 = 7_211;

/// A sweep's place in its cycle, its rate in cycles a control step, how large it is, and the capacitor that rounds it.
#[derive(Clone, Copy, Debug)]
struct EnsembleSweep {
    phase: f64,
    step: f64,
    swing: f64,
    rounded: f64,
    keeps: f64,
}

impl EnsembleSweep {
    /// A sweep starting at a phase, at a rate in hertz, worked out every control step at a control rate.
    fn new(phase: f64, hertz: f64, swing: f64, control_rate: f64) -> EnsembleSweep {
        let keeps = (-std::f64::consts::TAU * hertz * ROUNDING_MULTIPLE / control_rate).exp();
        EnsembleSweep { phase, step: hertz / control_rate, swing, rounded: charging(phase), keeps }
    }

    /// The next control step's value, from -1 to 1 before its size, times its swing in samples.
    fn advance(&mut self) -> f64 {
        self.phase = (self.phase + self.step).fract();
        self.rounded = charging(self.phase) + (self.rounded - charging(self.phase)) * self.keeps;
        self.rounded * self.swing
    }

    /// Go on from where another sweep stands, at this one's own rate and size.
    fn carry(&mut self, from: &EnsembleSweep) {
        self.phase = from.phase;
        self.rounded = from.rounded;
    }
}

/// The charging curve at a place in its cycle, from -1 to 1: a rise along a capacitor's charge `1 - e^(-t/τ)`, scaled
/// to reach the top at the end of the rise, then a straight drop back.
fn charging(phase: f64) -> f64 {
    let charged = if phase < RISE_SHARE {
        let full = 1.0 - (-1.0 / CHARGE_SHARE).exp();
        (1.0 - (-phase / (RISE_SHARE * CHARGE_SHARE)).exp()) / full
    } else {
        1.0 - (phase - RISE_SHARE) / (1.0 - RISE_SHARE)
    };
    charged * 2.0 - 1.0
}

/// One line of the ensemble: its sweeps, its middle delay in samples and the share it strays by, the delay it reads at
/// and how far that moves a sample, its dark output filter and its hiss.
struct EnsembleLine {
    slow: EnsembleSweep,
    fast: EnsembleSweep,
    center: f64,
    stray: f64,
    delay: f64,
    delay_step: f64,
    output: EditedFilter<LowPassCascade>,
    hiss: Hiss,
}

pub(super) struct Ensemble {
    input: LineInput,
    lines: [EnsembleLine; LINES],
    depth: Smoother,
    age: Smoother,
    until_moved: usize,
}

impl Ensemble {
    /// An ensemble from the chorus's object, at a sample rate.
    pub(super) fn new(effect: &ChorusEffect, rate: f64) -> Ensemble {
        let control_rate = rate / CONTROL_SAMPLES as f64;
        let speed = effect.speed_factor();
        let tone = effect.tone_factor();
        let lines = std::array::from_fn(|place| {
            let size = SIZES[place] * rate;
            let slow_swing = SLOW_SWING_SECONDS * size;
            let fast_swing = FAST_SWING_SECONDS * size;
            EnsembleLine {
                slow: EnsembleSweep::new(
                    SLOW_PHASES[place],
                    SLOW_HERTZ * speed,
                    slow_swing,
                    control_rate,
                ),
                fast: EnsembleSweep::new(
                    FAST_PHASES[place],
                    FAST_HERTZ * speed,
                    fast_swing,
                    control_rate,
                ),
                center: CENTER_SECONDS * rate,
                stray: 0.0,
                delay: CENTER_SECONDS * rate,
                delay_step: 0.0,
                output: EditedFilter::new(LowPassCascade::new(OUTPUT, tone, rate), rate),
                hiss: Hiss::new(HISS_AMOUNT, rate),
            }
        });
        Ensemble {
            input: LineInput::new(
                EditedFilter::new(LowPassCascade::new(INPUT, tone, rate), rate),
                (LONGEST_SECONDS * rate).ceil() as usize,
            ),
            lines,
            depth: Smoother::at(effect.depth_factor(), SETTING_GLIDE_SECONDS, control_rate),
            age: Smoother::at(effect.age_factor(), SETTING_GLIDE_SECONDS, control_rate),
            until_moved: 0,
        }
    }

    /// Draw each line's own middle delay and hiss for an instrument, so that two instruments' ensembles differ.
    pub(super) fn seed(&mut self, number: u64) {
        let mut random = Random::new(SEED.wrapping_add(number));
        for (place, line) in self.lines.iter_mut().enumerate() {
            line.stray = CENTER_SPREAD * random.between(-1.0, 1.0);
            line.hiss.seed(SEED.wrapping_add(number * LINES as u64 + place as u64));
        }
    }

    pub(super) fn reset(&mut self) {
        self.input.reset();
        for line in &mut self.lines {
            line.output.reset();
            line.hiss.reset();
        }
    }

    /// Go on from the ensemble an edit replaces: its memory taken over whole, its filters and hiss where they stand, its
    /// sweeps where they stand and its depth and age gliding from where the other's stood, so that a change while
    /// sounding never jumps.
    pub(super) fn carry(&mut self, from: &mut Ensemble) {
        self.input.carry(&mut from.input);
        self.depth.carry(&from.depth);
        self.age.carry(&from.age);
        self.until_moved = from.until_moved;
        for (line, old) in self.lines.iter_mut().zip(from.lines.iter_mut()) {
            line.slow.carry(&old.slow);
            line.fast.carry(&old.fast);
            line.stray = old.stray;
            line.delay = old.delay;
            line.delay_step = old.delay_step;
            line.output.carry(&old.output);
            std::mem::swap(&mut line.hiss, &mut old.hiss);
        }
    }

    /// The lines' delays for the next control step, each moving to its new place in a straight line.
    fn move_lines(&mut self) {
        self.until_moved = CONTROL_SAMPLES;
        self.depth.advance();
        self.age.advance();
        let (depth, age) = (self.depth.value(), self.age.value());
        for line in &mut self.lines {
            let swept = line.slow.advance() + line.fast.advance();
            let center = line.center * (1.0 + line.stray * age);
            let target = center + swept * depth;
            line.delay_step = (target - line.delay) / CONTROL_SAMPLES as f64;
        }
    }

    /// Move the lines on by a control step at once, and give the delays they then read at, in samples.
    pub(super) fn step_delays(&mut self) -> [f64; LINES] {
        self.move_lines();
        for line in &mut self.lines {
            line.delay += line.delay_step * CONTROL_SAMPLES as f64;
        }
        self.delays()
    }

    /// The delays each line reads at now, in samples.
    pub(super) fn delays(&self) -> [f64; LINES] {
        std::array::from_fn(|line| self.lines[line].delay)
    }

    /// One sample through the ensemble: the sides' mono sum into the memory, and each side's mix of the lines.
    #[inline]
    pub(super) fn process(&mut self, input: StereoPair) -> StereoPair {
        if self.until_moved == 0 {
            self.move_lines();
        }
        self.until_moved -= 1;
        let mono = (input.left + input.right) / 2.0;
        self.input.push(mono);
        let age = self.age.value();
        let mut read = [0.0; LINES];
        for (out, line) in read.iter_mut().zip(self.lines.iter_mut()) {
            line.delay += line.delay_step;
            let copy = self.input.read(line.delay) + line.hiss.process(mono) * age;
            *out = line.output.process(copy);
            line.output.filter_mut().flush();
        }
        let [left, middle, right] = read;
        StereoPair {
            left: (left + middle * MIDDLE_SHARE) * SIDE_LEVEL,
            right: (right + middle * MIDDLE_SHARE) * SIDE_LEVEL,
        }
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_core::editing::edited::SavedObject;

    use super::*;
    use crate::dsp::testing::{RATE, SECOND, TWO_SECONDS};
    use crate::effects::chorus::constants;

    const CENTS_AN_OCTAVE: f64 = 1200.0;
    /// Depth at the circuit's own, in percent.
    const OWN_DEPTH: i64 = 50;

    /// The ensemble at the circuit's own speed, Depth as given.
    fn ensemble(depth: i64) -> Ensemble {
        let spec = Data::Map(vec![(constants::DEPTH.into(), Data::whole(depth))]);
        let mut ensemble = Ensemble::new(&ChorusEffect::from_data(&spec), RATE);
        let seed = 1;
        ensemble.seed(seed);
        ensemble
    }

    /// Each line bends its copy's pitch by between 10 and 40 cents at its peak at the circuit's own depth, as the
    /// string ensembles' shimmer does, and by none at no Depth: a copy read at a delay growing by `d` samples a sample
    /// plays at `1 - d` of its pitch.
    #[test]
    fn the_shimmer_bends_each_copy_by_some_cents() {
        let peak_cents = |depth: i64| {
            let mut ensemble = ensemble(depth);
            let mut peak: f64 = 0.0;
            for place in 0..TWO_SECONDS {
                let before = ensemble.delays();
                ensemble.process(StereoPair::default());
                let bends = ensemble.delays().into_iter().zip(before).map(|(now, was)| {
                    let ratio = 1.0 - (now - was);
                    (CENTS_AN_OCTAVE * ratio.log2()).abs()
                });
                if place > SECOND / 2 {
                    peak = bends.fold(peak, f64::max);
                }
            }
            peak
        };
        let (least, most) = (10.0, 40.0);
        let at_own = peak_cents(OWN_DEPTH);
        assert!((least..most).contains(&at_own), "{at_own:.1} cents");
        let none = 0.01;
        assert!(peak_cents(0) < none);
    }
}
