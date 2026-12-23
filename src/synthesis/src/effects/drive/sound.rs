// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drive: the mix shaped by a curve. Soft and Warm saturate, Warm leaning to one side for even harmonics; Hard clips;
//! Fold folds back past full scale and Wrap wraps round, the harsh digital sounds of cheap grooveboxes.
//!
//! A curve pushed hard makes harmonics far above half the sample rate, which would fold back down as tones unrelated to
//! the note. Two things keep them out: the curve runs at twice the rate, Fold and Wrap at eight times, since their
//! folds make harmonics far higher than a saturator's, between a linear-phase halfband interpolator and decimator, whose even phase
//! keeps a jump's peak where a band-limited jump's must be,
//! and at that rate each sample is the curve's average over the sample's span rather than its value at one instant,
//! worked out from the curve's antiderivative. Mix blends the shaped sound with the sound at twice the rate, before the
//! two come down together, so that the two line up.
//!
//! Each curve's level is matched: a sine at the reference level comes out as loud as it went in, at every Amount, so
//! that turning Drive up changes the tone rather than the loudness. Amount 0 leaves the sound untouched, and Warm's lean,
//! which makes a steady offset along with its even harmonics, is followed by a DC blocker.

use std::f64::consts::{PI, TAU};

use crate::dsp::one_pole::OnePoleHighpass;
use crate::dsp::oversample::{LinearHalfband, SteepDecimator};
use crate::dsp::saturation::{log_cosh, CLOSEST_INPUTS};
use crate::dsp::SQUARED;

const MOST_GAIN: f64 = 20.0;
/// Halving and twice, the curves' own constants: a fold's quarter turn and a wrap's span of -1 to 1; and half, where a
/// hard clip's antiderivative meets its straight part.
const HALVING: f64 = 2.0;
const WRAP_SPAN: f64 = 2.0;
const HARD_KNEE: f64 = 0.5;
const MOST_FOLDING_GAIN: f64 = 4.0;
const WARM_LEAN: f64 = 0.3;

/// The level a sine keeps through every curve at every Amount, its peak 6 dB under full scale; the points of a cycle
/// its loudness is measured over; and the most and least the matching may scale by.
const REFERENCE_LEVEL: f64 = 0.5;
const LEVEL_POINTS: usize = 256;
const MOST_LEVEL: f64 = 4.0;
const LEAST_LEVEL: f64 = 0.25;
/// How many times the rate Fold and Wrap run at, as three halfbands in a row, and the others at, as one.
const FOLDING_STAGES: usize = 3;
const SATURATING_STAGES: usize = 1;
/// The corner of the high-pass after Warm that takes the lean's steady offset away.
const DC_HERTZ: f64 = 5.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum DriveCurve {
    Soft,
    Warm,
    Hard,
    Fold,
    Wrap,
}

/// Drive: its curve, how hard it pushes, the scale and offset that keep the curve at full scale and silence silent, the
/// oversampling's halfband, and the last driven input at twice the rate.
pub(crate) struct Drive {
    curve: DriveCurve,
    gain: f64,
    scale: f64,
    offset: f64,
    /// What the shaped sound is scaled by so that a sine at the reference level keeps its loudness.
    level: f64,
    /// Whether Amount is 0, when the sound passes untouched.
    bypassed: bool,
    /// The halfbands, each doubling the rate, and how many are used.
    halfbands: [LinearHalfband; FOLDING_STAGES],
    stages: usize,
    /// The last step down to the rate, steeper than a halfband, so that nothing above half the rate folds back.
    last_step_down: Box<SteepDecimator>,
    previous: f64,
    /// What takes the steady offset away after Warm.
    blocker: OnePoleHighpass,
}

impl Drive {
    /// Drive by a curve at an amount from 0 to 1, at a sample rate.
    pub(crate) fn new(curve: DriveCurve, amount: f64, rate: f64) -> Drive {
        let most = if matches!(curve, DriveCurve::Fold | DriveCurve::Wrap) {
            MOST_FOLDING_GAIN
        } else {
            MOST_GAIN
        };
        let gain = 1.0 + amount * most;
        let mut offset = 0.0;
        let mut scale = 1.0 / gain.tanh();
        if curve == DriveCurve::Warm {
            // Leaning before the curve and taking the lean's own level away again leaves silence silent; the scale is the
            // larger of the two extremes, so that the curve reaches full scale on one side and stays under it on the other.
            offset = WARM_LEAN.tanh();
            scale =
                1.0 / ((gain + WARM_LEAN).tanh() - offset).max(offset - (WARM_LEAN - gain).tanh());
        }
        let stages = if matches!(curve, DriveCurve::Fold | DriveCurve::Wrap) {
            FOLDING_STAGES
        } else {
            SATURATING_STAGES
        };
        let mut drive = Drive {
            curve,
            gain,
            scale,
            offset,
            level: 1.0,
            bypassed: amount <= 0.0,
            halfbands: [LinearHalfband::default(); FOLDING_STAGES],
            stages,
            last_step_down: Box::default(),
            previous: 0.0,
            blocker: OnePoleHighpass::new(DC_HERTZ, rate),
        };
        drive.level = drive.matched_level();
        drive
    }

    /// What the shaped sound is scaled by so that a sine at the reference level comes out as loud as it went in: the
    /// sine's loudness over the shaped sine's, across one cycle, held between the least and the most.
    fn matched_level(&self) -> f64 {
        let (mut sine_power, mut shaped_power) = (0.0, 0.0);
        for point in 0..LEVEL_POINTS {
            let sine = REFERENCE_LEVEL * (TAU * point as f64 / LEVEL_POINTS as f64).sin();
            sine_power += sine * sine;
            shaped_power += self.shaped(sine * self.gain).powi(SQUARED);
        }
        if shaped_power <= 0.0 {
            return 1.0;
        }
        (sine_power / shaped_power).sqrt().clamp(LEAST_LEVEL, MOST_LEVEL)
    }

    /// The curve at a driven input.
    #[inline]
    fn shaped(&self, driven: f64) -> f64 {
        match self.curve {
            DriveCurve::Soft => driven.tanh() * self.scale,
            DriveCurve::Warm => ((driven + WARM_LEAN).tanh() - self.offset) * self.scale,
            DriveCurve::Hard => driven.clamp(-1.0, 1.0),
            DriveCurve::Fold => (driven * PI / HALVING).sin(),
            DriveCurve::Wrap => (driven + 1.0).rem_euclid(WRAP_SPAN) - 1.0,
        }
    }

    /// The level that a level comes out at, its loudness matched, before the oversampling's filters and Warm's DC
    /// blocker.
    pub(crate) fn level_out(&self, level: f64) -> f64 {
        if self.bypassed {
            return level;
        }
        self.shaped(level * self.gain) * self.level
    }

    /// The curve's antiderivative at a driven input, each continuous, so that its difference over a span is the curve's
    /// area there.
    #[inline]
    fn antiderivative(&self, driven: f64) -> f64 {
        match self.curve {
            DriveCurve::Soft => log_cosh(driven) * self.scale,
            DriveCurve::Warm => (log_cosh(driven + WARM_LEAN) - self.offset * driven) * self.scale,
            DriveCurve::Hard if driven.abs() <= 1.0 => driven * driven / HALVING,
            DriveCurve::Hard => driven.abs() - HARD_KNEE,
            DriveCurve::Fold => -(driven * PI / HALVING).cos() * HALVING / PI,
            // Each cycle of the wrap adds nothing to the area, so only the place in the cycle counts.
            DriveCurve::Wrap => {
                let place = (driven + 1.0).rem_euclid(WRAP_SPAN);
                place * place / HALVING - place
            }
        }
    }

    // Antiderivative anti-aliasing after Parker, Zavalishin and Le Bivic, "Reducing the aliasing of nonlinear
    // waveshaping using continuous-time convolution" (DAFx 2016), and Bilbao, Esqueda, Parker and Välimäki,
    // "Antiderivative antialiasing for memoryless nonlinearities" (IEEE SPL 2017); our own implementation.
    /// The curve's average over the span from the last driven input to this one.
    #[inline]
    fn averaged(&mut self, input: f64) -> f64 {
        let driven = input * self.gain;
        let span = driven - self.previous;
        let out = if span.abs() < CLOSEST_INPUTS {
            self.shaped((driven + self.previous) / HALVING)
        } else {
            (self.antiderivative(driven) - self.antiderivative(self.previous)) / span
        };
        self.previous = driven;
        out
    }

    /// One sample shaped and blended with the sound by a Mix from 0 to 1.
    #[inline]
    pub(crate) fn process(&mut self, dry: f64, mix: f64) -> f64 {
        if self.bypassed {
            return dry;
        }
        let out = self.oversampled(0, dry, mix);
        if self.curve == DriveCurve::Warm {
            return self.blocker.process(out);
        }
        out
    }

    /// A sample shaped at the rate the halfbands from this one on give: made two by this halfband, each made more by the
    /// next or shaped and blended at the last, then brought back down by this halfband.
    // Recursion over at most three stages keeps one path for the 2x and the 8x curves; it is inlined into a fixed chain.
    #[inline]
    fn oversampled(&mut self, stage: usize, dry: f64, mix: f64) -> f64 {
        let (first, second) = self.halfbands[stage].up(dry);
        let (first, second) = if stage + 1 < self.stages {
            (self.oversampled(stage + 1, first, mix), self.oversampled(stage + 1, second, mix))
        } else {
            (self.blended(first, mix), self.blended(second, mix))
        };
        if stage == 0 {
            return self.last_step_down.down(first, second);
        }
        self.halfbands[stage].down(first, second)
    }

    /// A sample at the top rate shaped, its level matched, and blended with itself by Mix.
    #[inline]
    fn blended(&mut self, dry: f64, mix: f64) -> f64 {
        let wet = self.averaged(dry) * self.level;
        dry + (wet - dry) * mix
    }

    /// Go on from the Drive an edit replaces: its oversampling filters' states where it runs as many stages, and the
    /// samples its curve and its DC blocker remember, so that no edit starts them from rest.
    pub(crate) fn carry(&mut self, from: &Drive) {
        if self.stages == from.stages {
            self.halfbands = from.halfbands;
            *self.last_step_down = *from.last_step_down;
        }
        self.previous = from.previous;
        self.blocker.carry(&from.blocker);
    }

    /// Back to rest: the halfbands, the last input and the DC blocker silent.
    pub(crate) fn reset(&mut self) {
        self.halfbands = [LinearHalfband::default(); FOLDING_STAGES];
        *self.last_step_down = SteepDecimator::default();
        self.previous = 0.0;
        self.blocker.reset();
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use super::*;
    use crate::constants::spec;
    use crate::dsp::spectrum::stray_decibels_under;
    use crate::dsp::testing::{RATE, SECOND};

    /// The note the tests play, its loud level, and a curve's Amount where the tests push it.
    const NOTE: usize = 220;
    const LOUD: f64 = 0.9;
    const PUSHED: f64 = 0.8;
    const CURVES: [DriveCurve; 5] =
        [DriveCurve::Soft, DriveCurve::Warm, DriveCurve::Hard, DriveCurve::Fold, DriveCurve::Wrap];

    /// Two seconds of a loud sine at a whole number of hertz.
    fn sine(hertz: usize, amplitude: f64) -> Vec<f64> {
        (0..SECOND + SECOND)
            .map(|place| amplitude * (TAU * hertz as f64 * place as f64 / SECOND as f64).sin())
            .collect()
    }

    fn driven(curve: DriveCurve, input: &[f64]) -> Vec<f32> {
        let mut drive = Drive::new(curve, 1.0, RATE);
        input.iter().map(|sample| drive.process(*sample, 1.0) as f32).collect()
    }

    /// Every curve pushed hard on a high note stays clean where it is heard: on a 5 kHz note at full Amount, its stray
    /// tones under 18 kHz lie 40 dB under its harmonics.
    #[test]
    fn every_curve_on_a_high_note_stays_clean_where_it_is_heard() {
        let hertz = 5_003;
        let heard_under = 18_000;
        let most_stray = -40.0;
        let input = sine(hertz, PUSHED);
        for curve in CURVES {
            let stray = stray_decibels_under(&driven(curve, &input), SECOND, hertz, heard_under);
            assert!(stray < most_stray, "curve {:?}: {stray:.1} dB", curve as u8);
        }
    }

    /// The loudness of a second of sound, as the root of its mean square.
    fn loudness(samples: &[f32]) -> f64 {
        (samples.iter().map(|sample| (*sample as f64).powi(SQUARED)).sum::<f64>()
            / samples.len() as f64)
            .sqrt()
    }

    /// Every curve at every Amount keeps a sine at the reference level as loud as it went in, within a decibel, so that
    /// turning Drive up changes the tone rather than the loudness.
    #[test]
    fn every_curve_keeps_the_reference_level() {
        let input = sine(NOTE, REFERENCE_LEVEL);
        let (light, half) = (0.1, 0.5);
        let kept = loudness(&input.iter().map(|sample| *sample as f32).collect::<Vec<f32>>());
        for curve in CURVES {
            for amount in [light, half, 1.0] {
                let mut drive = Drive::new(curve, amount, RATE);
                let out: Vec<f32> =
                    input.iter().map(|sample| drive.process(*sample, 1.0) as f32).collect();
                let decibels =
                    crate::dsp::DECIBELS_A_DECADE * (loudness(&out[SECOND..]) / kept).log10();
                assert!(
                    decibels.abs() < 1.0,
                    "curve {:?} at {amount}: {decibels:.2} dB",
                    curve as u8
                );
            }
        }
    }

    /// Drive steps aside where it should: at Amount 0 it leaves the sound untouched on every curve, at no Mix the sound
    /// comes through whole, delayed only by the halfband, and silence stays silent at any setting.
    #[test]
    fn drive_steps_aside_at_no_amount_no_mix_and_in_silence() {
        let input = sine(NOTE, LOUD);
        for curve in CURVES {
            let mut untouched = Drive::new(curve, 0.0, RATE);
            assert!(
                input.iter().all(|sample| untouched.process(*sample, 1.0) == *sample),
                "curve {:?}",
                curve as u8
            );
            let mut quiet = Drive::new(curve, 1.0, RATE);
            let loudest_silence = (0..SECOND)
                .map(|_| quiet.process(0.0, 1.0))
                .fold(0.0f64, |most, sample| most.max(sample.abs()));
            let silent = 1e-9;
            assert!(loudest_silence < silent, "curve {:?}: {loudest_silence}", curve as u8);
        }
        let mut dry = Drive::new(DriveCurve::Hard, 1.0, RATE);
        let level = 0.5;
        let (other_note, near) = (200, 0.01);
        let out: Vec<f64> =
            sine(other_note, level).iter().map(|sample| dry.process(*sample, 0.0)).collect();
        let loudest = out[SECOND..].iter().fold(0.0f64, |most, sample| most.max(sample.abs()));
        assert!((loudest - level).abs() < near, "{loudest}");
    }

    /// No two curves shape a loud sine alike.
    #[test]
    fn no_two_curves_shape_alike() {
        let input = sine(NOTE, LOUD);
        let shapes: Vec<Vec<f64>> = CURVES
            .iter()
            .map(|curve| {
                let mut drive = Drive::new(*curve, PUSHED, RATE);
                input.iter().map(|sample| drive.process(*sample, 1.0)).collect()
            })
            .collect();
        for (place, shape) in shapes.iter().enumerate() {
            for other in &shapes[place + 1..] {
                assert_ne!(shape, other);
            }
        }
    }

    /// What the filter after Warm takes from the lowest bass is the same at 48 and at 96 kHz: a 10 Hz sine at no Mix, so
    /// that only the filter acts on it, comes out as loud at both.
    #[test]
    fn warm_plays_the_lowest_bass_alike_at_every_sample_rate() {
        let (lowest, slight, twice, near_decibels) = (10.0, 1, 2, 0.05);
        let warm = Data::map_of(vec![
            (spec::EFFECT, spec::DRIVE_EFFECT.into()),
            (spec::CURVE, spec::WARM.into()),
            (spec::AMOUNT, Data::whole(slight)),
            (spec::MIX, Data::whole(0)),
        ]);
        let [usual, doubled] = [SECOND, SECOND * twice].map(|rate| {
            let mut effect = crate::effects::compiled(std::slice::from_ref(&warm), rate as f64);
            let turn = TAU * lowest / rate as f64;
            let mut bass: Vec<f32> =
                (0..rate * twice).map(|place| (turn * place as f64).sin() as f32).collect();
            effect[0].apply(&mut bass);
            loudness(&bass[rate..])
        });
        let apart = crate::dsp::testing::decibels(doubled / usual);
        assert!(apart.abs() < near_decibels, "{apart:.2} dB apart");
    }

    /// Warm's lean makes even harmonics but leaves no steady offset: a loud sine through it averages to nothing.
    #[test]
    fn warm_leaves_no_offset() {
        let input = sine(NOTE, LOUD);
        let mut drive = Drive::new(DriveCurve::Warm, 1.0, RATE);
        let out: Vec<f64> = input.iter().map(|sample| drive.process(*sample, 1.0)).collect();
        let late = &out[SECOND..];
        let offset = late.iter().sum::<f64>() / late.len() as f64;
        let no_offset = 1e-3;
        assert!(offset.abs() < no_offset, "{offset}");
    }
}
