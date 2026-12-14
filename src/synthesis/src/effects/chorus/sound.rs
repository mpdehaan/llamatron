// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of the Chorus: one input stage and one short delay memory, read by each of the circuit's lines at a delay
//! its sweeps move, each line darkened and hissing as a bucket-brigade line does, and the lines mixed to the two sides.
//!
//! Ensemble 1 follows the three-line ensembles of the 1970s divide-down string machines: three lines a third
//! of a cycle apart, each swept by a slow drift near 0.6 Hz and a shimmer near 6 Hz. Each sweep is a capacitor's
//! charging curve (a quick rise that flattens, then a drop), rounded by the large capacitor before the line's clock, so
//! that a line's detune is lopsided over its cycle; the phases are only roughly thirds and the sizes differ a little,
//! as the filter networks that made the hardware's phases left them. A two-pole low-pass at 8.5 kHz comes before the
//! memory and one at 7 kHz after each line. No dry sound joins the lines at full Mix.

use llamatron_core::editing::described::HasSettings;

use super::settings::{ChorusCircuit, ChorusEffect};
use super::CIRCUIT;
use crate::dsp::delay_line::DelayLine;
use crate::dsp::hiss::{Hiss, TAIL_SECONDS};
use crate::dsp::resample::StereoPair;
use crate::dsp::saturation::{AntialiasedCurve, SOFT_LIMIT};
use crate::dsp::smoother::Smoother;
use crate::dsp::{Biquad, Random};

/// How many lines Ensemble 1 has.
const LINES: usize = 3;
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
/// How far a line's middle delay strays from the circuit's, a share either way, drawn for the instrument.
const CENTER_SPREAD: f64 = 0.02;
/// The charging curve: the share of its cycle spent rising, and its time constant as a share of the rise.
const RISE_SHARE: f64 = 0.75;
const CHARGE_SHARE: f64 = 0.35;
/// How many times a sweep's rate the capacitor before the clock rounds it at.
const ROUNDING_MULTIPLE: f64 = 3.0;
/// The low-passes before the memory and after each line, in hertz, with their Qs.
const INPUT_HERTZ: f64 = 8_500.0;
const INPUT_Q: f64 = 1.3;
const OUTPUT_HERTZ: f64 = 7_000.0;
const OUTPUT_Q: f64 = 1.1;
/// The input amplifier's headroom: what it limits softly at, well above a sound at full scale.
const INPUT_HEADROOM: f64 = 2.0;
/// The memory's length, longer than any line's delay.
const LONGEST_SECONDS: f64 = 0.016;
/// How often the lines' delays are worked out, in samples, each moving in a straight line between.
const CONTROL_SAMPLES: usize = 16;
/// How loud each line hisses, as a share of the tape's loudest hiss.
const HISS_AMOUNT: f64 = 0.12;
/// How each side mixes the lines: its own outer line and the middle line, shared, somewhat softer, so that the sides
/// are about half alike; and what keeps each side as loud as what comes in, the lines' sum brought to one line's level
/// and made up by the 1.8 dB a held saw chord at full Mix measured lost, as the lines sweep apart and their filters
/// darken them.
const MIDDLE_SHARE: f64 = 0.7;
const MAKE_UP: f64 = 1.226;
const SIDE_LEVEL: f64 = MAKE_UP / (1.0 + MIDDLE_SHARE);
/// How long Depth takes to glide to where it is set, in seconds, so that a change while sounding never jumps the
/// lines' delays.
const DEPTH_GLIDE_SECONDS: f64 = 0.2;
const SEED: u64 = 7_211;

/// A sweep's place in its cycle, its rate in cycles a control step, how large it is, and the capacitor that rounds it.
#[derive(Clone, Copy, Debug)]
struct ChorusSweep {
    phase: f64,
    step: f64,
    swing: f64,
    rounded: f64,
    keeps: f64,
}

impl ChorusSweep {
    /// A sweep starting at a phase, at a rate in hertz, worked out every control step at a control rate.
    fn new(phase: f64, hertz: f64, swing: f64, control_rate: f64) -> ChorusSweep {
        let keeps = (-std::f64::consts::TAU * hertz * ROUNDING_MULTIPLE / control_rate).exp();
        ChorusSweep { phase, step: hertz / control_rate, swing, rounded: charging(phase), keeps }
    }

    /// The next control step's value, from -1 to 1 before its size, times its swing in samples.
    fn advance(&mut self) -> f64 {
        self.phase = (self.phase + self.step).fract();
        self.rounded = charging(self.phase) + (self.rounded - charging(self.phase)) * self.keeps;
        self.rounded * self.swing
    }

    /// Go on from where another sweep stands, at this one's own rate and size.
    fn carry(&mut self, from: &ChorusSweep) {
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

/// One line of the ensemble: its sweeps, its middle delay in samples, the delay it reads at and how far that moves a
/// sample, its dark output filter and its hiss.
struct EnsembleLine {
    slow: ChorusSweep,
    fast: ChorusSweep,
    center: f64,
    delay: f64,
    delay_step: f64,
    output: Biquad,
    hiss: Hiss,
}

pub(crate) struct Chorus {
    memory: DelayLine,
    input: Biquad,
    limit: AntialiasedCurve,
    lines: [EnsembleLine; LINES],
    depth: Smoother,
    until_moved: usize,
    tail: usize,
}

impl Chorus {
    /// A chorus from its object, at a sample rate.
    pub(crate) fn compiled(effect: &ChorusEffect, rate: f64) -> Chorus {
        let ChorusCircuit::Ensemble1 = effect.get(&CIRCUIT);
        let control_rate = rate / CONTROL_SAMPLES as f64;
        let speed = effect.speed_factor();
        let lines = std::array::from_fn(|place| {
            let size = SIZES[place] * rate;
            let slow_swing = SLOW_SWING_SECONDS * size;
            let fast_swing = FAST_SWING_SECONDS * size;
            EnsembleLine {
                slow: ChorusSweep::new(
                    SLOW_PHASES[place],
                    SLOW_HERTZ * speed,
                    slow_swing,
                    control_rate,
                ),
                fast: ChorusSweep::new(
                    FAST_PHASES[place],
                    FAST_HERTZ * speed,
                    fast_swing,
                    control_rate,
                ),
                center: CENTER_SECONDS * rate,
                delay: CENTER_SECONDS * rate,
                delay_step: 0.0,
                output: Biquad::low_pass(OUTPUT_HERTZ, OUTPUT_Q, rate),
                hiss: Hiss::new(HISS_AMOUNT, rate),
            }
        });
        Chorus {
            memory: DelayLine::new((LONGEST_SECONDS * rate).ceil() as usize),
            input: Biquad::low_pass(INPUT_HERTZ, INPUT_Q, rate),
            limit: AntialiasedCurve::default(),
            lines,
            depth: Smoother::at(effect.depth_factor(), DEPTH_GLIDE_SECONDS, control_rate),
            until_moved: 0,
            tail: (TAIL_SECONDS * rate) as usize,
        }
    }

    /// Draw each line's own middle delay and hiss for an instrument, so that two instruments' ensembles differ.
    pub(crate) fn seed(&mut self, number: u64) {
        let mut random = Random::new(SEED.wrapping_add(number));
        for (place, line) in self.lines.iter_mut().enumerate() {
            line.center *= 1.0 + CENTER_SPREAD * random.between(-1.0, 1.0);
            line.hiss.seed(SEED.wrapping_add(number * LINES as u64 + place as u64));
        }
    }

    /// How many samples it sounds after its input ends: as long as its hiss follows the sound.
    pub(crate) fn tail_samples(&self) -> usize {
        self.tail
    }

    pub(crate) fn reset(&mut self) {
        self.memory.reset();
        self.input.reset();
        self.limit = AntialiasedCurve::default();
        for line in &mut self.lines {
            line.output.reset();
            line.hiss.reset();
        }
    }

    /// Go on from the chorus an edit replaces: its memory and filters taken over whole, its sweeps where they stand and
    /// its depth gliding from where the other's stood, so that a change of Speed or Depth while sounding never jumps.
    pub(crate) fn carry(&mut self, from: &mut Chorus) {
        std::mem::swap(&mut self.memory, &mut from.memory);
        std::mem::swap(&mut self.input, &mut from.input);
        self.limit = from.limit;
        self.depth.carry(&from.depth);
        self.until_moved = from.until_moved;
        for (line, old) in self.lines.iter_mut().zip(from.lines.iter_mut()) {
            line.slow.carry(&old.slow);
            line.fast.carry(&old.fast);
            line.center = old.center;
            line.delay = old.delay;
            line.delay_step = old.delay_step;
            std::mem::swap(&mut line.output, &mut old.output);
            std::mem::swap(&mut line.hiss, &mut old.hiss);
        }
    }

    /// The lines' delays for the next control step, each moving to its new place in a straight line.
    fn move_lines(&mut self) {
        self.until_moved = CONTROL_SAMPLES;
        self.depth.advance();
        let depth = self.depth.value();
        for line in &mut self.lines {
            let swept = line.slow.advance() + line.fast.advance();
            let target = line.center + swept * depth;
            line.delay_step = (target - line.delay) / CONTROL_SAMPLES as f64;
        }
    }

    /// One sample through the ensemble: the sides' mono sum into the memory, and each side's mix of the lines.
    #[inline]
    pub(crate) fn process(&mut self, input: StereoPair) -> StereoPair {
        if self.until_moved == 0 {
            self.move_lines();
        }
        self.until_moved -= 1;
        let mono = (input.left + input.right) / 2.0;
        let limited = self.limit.process(&SOFT_LIMIT, mono / INPUT_HEADROOM) * INPUT_HEADROOM;
        self.memory.push(self.input.process(limited));
        let mut read = [0.0; LINES];
        for (out, line) in read.iter_mut().zip(self.lines.iter_mut()) {
            line.delay += line.delay_step;
            let copy = self.memory.read(line.delay) + line.hiss.process(mono);
            *out = line.output.process(copy);
            line.output.flush();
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
    use crate::dsp::testing::{decibels, rms, saw, sine, RATE, SECOND, TENTH_SECOND, TWO_SECONDS};
    use crate::effects::chorus::constants;

    const TONE_HERTZ: f64 = 1_000.0;
    const CENTS_AN_OCTAVE: f64 = 1200.0;
    /// Depth at the circuit's own and at its most, in percent.
    const OWN_DEPTH: i64 = 50;
    const FULL_DEPTH: i64 = 100;
    /// The ensemble's settings at the circuit's own speed and depth, Depth as given.
    fn ensemble(depth: i64) -> Chorus {
        let spec = Data::Map(vec![(constants::DEPTH.into(), Data::whole(depth))]);
        let mut chorus = Chorus::compiled(&ChorusEffect::from_data(&spec), RATE);
        let seed = 1;
        chorus.seed(seed);
        chorus
    }

    /// A tone through the ensemble, both sides, for some samples.
    fn through(chorus: &mut Chorus, samples: usize) -> Vec<StereoPair> {
        (0..samples)
            .map(|place| {
                let tone = sine(TONE_HERTZ, 1.0, place);
                chorus.process(StereoPair { left: tone, right: tone })
            })
            .collect()
    }

    /// How many times a side crosses zero upward, from a tenth of a second on.
    fn crossings_of(sides: &[StereoPair], side: fn(&StereoPair) -> f64) -> usize {
        let settled = TENTH_SECOND;
        let values: Vec<f64> = sides[settled..].iter().map(side).collect();
        let pair = 2;
        values.windows(pair).filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0).count()
    }

    /// The lines' pitch is centered: over seconds, each side of a 1 kHz tone crosses zero as often as the tone does, the
    /// sweeps bending it up and down by as much.
    #[test]
    fn the_ensembles_pitch_is_centered_on_the_tones() {
        let mut chorus = ensemble(FULL_DEPTH);
        let seconds = 4;
        let sides = through(&mut chorus, SECOND * seconds);
        let settled_seconds = seconds as f64 - TENTH_SECOND as f64 / RATE;
        let expected = TONE_HERTZ * settled_seconds;
        let stray = 3.0;
        for side in [|pair: &StereoPair| pair.left, |pair: &StereoPair| pair.right] {
            let heard = crossings_of(&sides, side) as f64;
            assert!((heard - expected).abs() <= stray, "{heard} against {expected}");
        }
    }

    /// Each line bends its copy's pitch by between 10 and 40 cents at its peak at the circuit's own depth, as the
    /// string ensembles' shimmer does, and by none at no Depth: a copy read at a delay growing by `d` samples a sample
    /// plays at `1 - d` of its pitch.
    #[test]
    fn the_shimmer_bends_each_copy_by_some_cents() {
        let peak_cents = |depth: i64| {
            let mut chorus = ensemble(depth);
            let mut peak: f64 = 0.0;
            for place in 0..TWO_SECONDS {
                let before: [f64; LINES] = std::array::from_fn(|line| chorus.lines[line].delay);
                chorus.process(StereoPair::default());
                let bends = chorus.lines.iter().zip(before).map(|(line, was)| {
                    let ratio = 1.0 - (line.delay - was);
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

    /// The two sides differ, each mixing its own outer line with the middle one, and both stay as loud as the tone
    /// within a few decibels.
    #[test]
    fn its_sides_differ_and_keep_the_tones_level() {
        let mut chorus = ensemble(OWN_DEPTH);
        let sides = through(&mut chorus, TWO_SECONDS);
        let lefts: Vec<f32> = sides.iter().map(|pair| pair.left as f32).collect();
        let rights: Vec<f32> = sides.iter().map(|pair| pair.right as f32).collect();
        let apart: Vec<f32> = lefts.iter().zip(&rights).map(|(left, right)| left - right).collect();
        let tone_rms = std::f64::consts::FRAC_1_SQRT_2;
        let (least_apart, near) = (0.01, 0.5);
        assert!(rms(&apart) > least_apart * tone_rms);
        for side in [&lefts, &rights] {
            let ratio = rms(side) / tone_rms;
            assert!((ratio - 1.0).abs() < near, "{ratio:.2}");
        }
    }

    /// The ensemble sounds apart from the other effects that move a sound's pitch, the Rotary and Wow & Flutter, each
    /// at its defaults and full Mix: a saw through each differs from the ensemble's by more than its own level.
    #[test]
    fn it_sounds_apart_from_the_other_effects_that_move_pitch() {
        let saw_hertz = 220.0;
        let heard = |name: &str| {
            let mut effect =
                crate::effects::compiled_effect(&[(crate::constants::spec::EFFECT, name.into())]);
            effect.seed(1);
            let mut left: Vec<f32> =
                (0..SECOND).map(|place| saw(saw_hertz, 1.0, place) as f32).collect();
            let mut right = left.clone();
            effect.apply_stereo(&mut left, &mut right);
            left.into_iter().map(f64::from).collect::<Vec<f64>>()
        };
        let ensemble = heard(constants::NAME);
        let least_apart = 0.0;
        for other in [crate::constants::spec::ROTARY, crate::effects::wow_flutter::constants::NAME]
        {
            let apart = crate::dsp::testing::difference_decibels(&ensemble, &heard(other));
            assert!(apart > least_apart, "{other}: {apart:.1} dB");
        }
    }

    /// Silence in gives silence out, hiss and all, once the sound has gone.
    #[test]
    fn silence_stays_silent() {
        let mut chorus = ensemble(FULL_DEPTH);
        let silent = (0..SECOND).map(|_| chorus.process(StereoPair::default()));
        assert!(silent.into_iter().all(|pair| pair.left == 0.0 && pair.right == 0.0));
    }

    /// The ensemble keeps the level of what comes in: a held C major chord of saws at the circuit's own settings and
    /// full Mix leaves each side within 1 dB of its loudness in, by the root of the mean square. Before its lines were
    /// made up, the left side lost 2.1 dB.
    #[test]
    fn the_ensemble_keeps_the_level() {
        let (c4, e4, g4, level) = (261.6, 329.6, 392.0, 0.3);
        let chord: Vec<f64> = (0..TWO_SECONDS)
            .map(|place| saw(c4, level, place) + saw(e4, level, place) + saw(g4, level, place))
            .collect();
        let mut chorus = Chorus::compiled(&ChorusEffect::from_data(&Data::Map(Vec::new())), RATE);
        chorus.seed(1);
        let sides: Vec<StereoPair> = chord
            .iter()
            .map(|tone| chorus.process(StereoPair { left: *tone, right: *tone }))
            .collect();
        let loudness = |samples: Vec<f64>| {
            decibels(rms(&samples.iter().map(|sample| *sample as f32).collect::<Vec<f32>>()))
        };
        let coming_in = loudness(chord[SECOND..].to_vec());
        let most_apart = 1.0;
        for side in [|pair: &StereoPair| pair.left, |pair: &StereoPair| pair.right] {
            let going_out = loudness(sides[SECOND..].iter().map(side).collect());
            assert!(
                (going_out - coming_in).abs() < most_apart,
                "{going_out:.2} against {coming_in:.2}"
            );
        }
    }
}
