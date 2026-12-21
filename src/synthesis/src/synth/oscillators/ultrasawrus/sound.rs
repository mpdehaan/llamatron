// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of Ultrasawrus: its stacks of saws, its sub and its saturation.

use std::f64::consts::{PI, SQRT_2};

use llamatron_core::editing::described::HasSettings;

use super::settings::{ChorusAmount, Saws, UltrasawrusOscillators, Width};
use super::stack::{
    even_cents, lanes, repeated_cents, stray, LaneState, Lanes, StereoWidth, LANES,
};
use super::{CHORUS, DRIVE, LOW_CUT, OCTAVE_DOWN, OCTAVE_UP, SAWS, SPREAD, SUB, WIDTH};
use crate::dsp::blep::sine;
use crate::dsp::oversample::Halfband;
use crate::dsp::saturation::SmoothTanh;
use crate::dsp::stereo_chorus::ChorusDepth;
use crate::dsp::unison::classic_cents;
use crate::dsp::{flushed, PERCENT, UNSEEDED};
use crate::synth::oscillators::{
    free_phase, frequency_of, type_move, CompiledOscillators, OscillatorModulation,
    OscillatorSample, OscillatorState, MOST_STEP,
};

const NINE_SAWS: usize = 9;
const SIXTEEN_SAWS: usize = 16;
const THIRTY_TWO_SAWS: usize = 32;
const SIXTY_FOUR_SAWS: usize = 64;
/// The detuning of the outermost saws at Spread 5, in cents.
const NINE_CENTS: f64 = 20.0;
const MANY_CENTS: f64 = 24.0;
const UP_CENTS: f64 = 18.0;
const DOWN_CENTS: f64 = 9.0;
const OCTAVE_DOWN_REACH: f64 = 0.35;
const HALF_REACH: f64 = 0.5;
const SPREAD_MIDDLE: f64 = 0.5;

const MAIN_GROUPS: usize = SIXTY_FOUR_SAWS / LANES;
const OCTAVE_GROUPS: usize = SIXTEEN_SAWS / LANES;
const UP_START: usize = MAIN_GROUPS;
const DOWN_START: usize = UP_START + OCTAVE_GROUPS;
const GROUPS: usize = DOWN_START + OCTAVE_GROUPS;

/// Each layer's level at 10, against the main stack.
const UP_LEVEL: f64 = 1.125;
const DOWN_LEVEL: f64 = 1.25;
const SUB_LEVEL: f64 = 1.47;
const MOST_DRIVE: f64 = 4.0;
const LEVEL: f64 = 0.8;
/// How many times the sample rate the saws and their saturation run at, which is the halfband's own factor.
const RATE_FACTOR: f64 = 2.0;

pub struct Ultrasawrus {
    saws: usize,
    /// The main stack's outermost detuning where its sets of eight stray, in cents.
    main_stray: Option<f64>,
    main: Vec<Lanes>,
    up: Vec<Lanes>,
    down: Vec<Lanes>,
    spread: f64,
    low_cut: LowCut,
    octave_up: f64,
    octave_down: f64,
    sub: f64,
    drive: f64,
    stereo: Stereo,
    chorus: Option<ChorusDepth>,
    fast_rate: f64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LowCut {
    On,
    Off,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stereo {
    Mono,
    Stereo,
}

/// What the saws' shares of the note's frequency are worked out from.
#[derive(Clone, Copy, PartialEq)]
struct SawDetuneInputs {
    saws: usize,
    scale: f64,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct UltrasawrusState {
    groups: [LaneState; GROUPS],
    sub_phase: f64,
    detuned_for: Option<SawDetuneInputs>,
    left: SawSide,
    right: SawSide,
}

/// What one side remembers.
#[derive(Clone, Copy, Default)]
struct SawSide {
    low: f64,
    saturation: SmoothTanh,
    halfband: Halfband,
}

/// The sum of a layer's saws.
#[derive(Clone, Copy, Default)]
struct StereoSum {
    left: f64,
    right: f64,
}

impl StereoSum {
    #[inline]
    fn plus(self, other: StereoSum, level: f64) -> StereoSum {
        StereoSum { left: self.left + other.left * level, right: self.right + other.right * level }
    }
}

/// The note's step a sample, and how loud each layer is, against the main stack.
struct Layers {
    step: f64,
    up: f64,
    down: f64,
    sub: f64,
}

impl Layers {
    /// What keeps the whole as loud as the main stack alone.
    #[inline]
    fn makeup(&self) -> f64 {
        let power = 1.0 + self.up * self.up + self.down * self.down + self.sub * self.sub;
        SQRT_2 / power.sqrt()
    }
}

/// Ultrasawrus from its settings, each layer's level a share of full.
pub(crate) fn compiled(settings: &UltrasawrusOscillators, rate: f64) -> CompiledOscillators {
    let share = |percent: i64| percent as f64 / PERCENT;
    let (width, stereo) = match settings.get(&WIDTH) {
        Width::Mono => (0.0, Stereo::Mono),
        Width::Half => (HALF_REACH, Stereo::Stereo),
        Width::Wide => (1.0, Stereo::Stereo),
    };
    let chorus = match settings.get(&CHORUS) {
        ChorusAmount::Light => Some(ChorusDepth::Light),
        ChorusAmount::Deep => Some(ChorusDepth::Deep),
        ChorusAmount::Off => None,
    };
    let low_cut = if settings.get(&LOW_CUT) { LowCut::On } else { LowCut::Off };
    let saws = settings.get(&SAWS);
    let cents = main_cents(saws);
    let set = if cents.len() < SIXTEEN_SAWS { cents.len() } else { LANES };
    let up = repeated_cents(SIXTEEN_SAWS, UP_CENTS);
    let down = repeated_cents(SIXTEEN_SAWS, DOWN_CENTS);
    let mut stack = Ultrasawrus {
        saws: cents.len(),
        main_stray: main_stray(saws),
        main: lanes(&cents, set, StereoWidth(width)),
        up: lanes(&up, LANES, StereoWidth(width)),
        down: lanes(&down, LANES, StereoWidth(width * OCTAVE_DOWN_REACH)),
        spread: share(settings.get(&SPREAD)),
        low_cut,
        octave_up: share(settings.get(&OCTAVE_UP)),
        octave_down: share(settings.get(&OCTAVE_DOWN)),
        sub: share(settings.get(&SUB)),
        drive: share(settings.get(&DRIVE)),
        stereo,
        chorus,
        fast_rate: rate * RATE_FACTOR,
    };
    stack.seed(UNSEEDED);
    CompiledOscillators::Ultrasawrus(Box::new(stack))
}

fn main_cents(saws: Saws) -> Vec<f64> {
    match saws {
        Saws::Seven => classic_cents(),
        Saws::Nine => even_cents(NINE_SAWS, NINE_CENTS),
        Saws::Sixteen => repeated_cents(SIXTEEN_SAWS, MANY_CENTS),
        Saws::ThirtyTwo => repeated_cents(THIRTY_TWO_SAWS, MANY_CENTS),
        Saws::SixtyFour => repeated_cents(SIXTY_FOUR_SAWS, MANY_CENTS),
    }
}

/// The outermost detuning of a main stack whose sets of eight stray from one another, in cents; seven and nine saws
/// are one set and stray not at all.
fn main_stray(saws: Saws) -> Option<f64> {
    match saws {
        Saws::Seven | Saws::Nine => None,
        Saws::Sixteen | Saws::ThirtyTwo | Saws::SixtyFour => Some(MANY_CENTS),
    }
}

impl Ultrasawrus {
    /// Stray the sets of eight from one another by the instrument's number and the play's seed.
    pub(crate) fn seed(&mut self, seed: u64) {
        if let Some(most) = self.main_stray {
            stray(&mut self.main, most, seed);
        }
        stray(&mut self.up, UP_CENTS, seed);
        stray(&mut self.down, DOWN_CENTS, seed);
    }

    pub(crate) fn free_run(&self, state: &mut OscillatorState, random: f64) {
        let state = &mut state.ultrasawrus;
        for (group, lanes) in state.groups.iter_mut().enumerate() {
            for (lane, phase) in lanes.phases.iter_mut().enumerate() {
                *phase = free_phase(random, group * LANES + lane) as f32;
            }
        }
        state.sub_phase = free_phase(random, GROUPS * LANES);
    }

    pub(crate) fn chorus(&self) -> Option<ChorusDepth> {
        self.chorus
    }

    pub(crate) fn is_stereo(&self) -> bool {
        self.stereo == Stereo::Stereo || self.chorus.is_some()
    }

    #[inline]
    pub(crate) fn sample(
        &self,
        state: &mut OscillatorState,
        pitch: f64,
        moves: OscillatorModulation,
    ) -> OscillatorSample {
        let state = &mut state.ultrasawrus;
        let moved = |base: f64, index: usize| (base + moves.of_type[index]).clamp(0.0, 1.0);
        let spread = moved(self.spread, type_move::SPREAD) / SPREAD_MIDDLE;
        self.detune(state, spread * spread);
        let step = (frequency_of(pitch + moves.pitch) / self.fast_rate).min(MOST_STEP);
        let layers = Layers {
            step,
            up: moved(self.octave_up, type_move::OCTAVE_UP) * UP_LEVEL,
            down: moved(self.octave_down, type_move::OCTAVE_DOWN) * DOWN_LEVEL,
            sub: moved(self.sub, type_move::SUB) * SUB_LEVEL,
        };
        let drive = moved(self.drive, type_move::DRIVE) * MOST_DRIVE;
        let first = self.fast_sample(state, &layers, drive);
        let second = self.fast_sample(state, &layers, drive);
        OscillatorSample::stereo(
            state.left.halfband.down(first.left, second.left) * LEVEL,
            state.right.halfband.down(first.right, second.right) * LEVEL,
        )
    }

    /// One of the samples at `RATE_FACTOR` times the rate.
    #[inline]
    fn fast_sample(&self, state: &mut UltrasawrusState, layers: &Layers, drive: f64) -> StereoSum {
        let main = self.main_saws(state, layers.step);
        let whole = self.add_layers(state, main, layers);
        let makeup = layers.makeup();
        StereoSum {
            left: state.left.driven(whole.left * makeup, drive),
            right: state.right.driven(whole.right * makeup, drive),
        }
    }

    #[inline]
    fn detune(&self, state: &mut UltrasawrusState, scale: f64) {
        let wanted = SawDetuneInputs { saws: self.saws, scale };
        if state.detuned_for == Some(wanted) {
            return;
        }
        detune_stack(&mut state.groups[..UP_START], &self.main, scale);
        detune_stack(&mut state.groups[UP_START..DOWN_START], &self.up, scale);
        detune_stack(&mut state.groups[DOWN_START..], &self.down, scale);
        state.detuned_for = Some(wanted);
    }

    #[inline]
    fn main_saws(&self, state: &mut UltrasawrusState, step: f64) -> StereoSum {
        let saws = sum(&mut state.groups[..UP_START], &self.main, step);
        if self.low_cut == LowCut::Off {
            return saws;
        }
        let coefficient = (PI * step).tan();
        StereoSum {
            left: state.left.cut(saws.left, coefficient),
            right: state.right.cut(saws.right, coefficient),
        }
    }

    #[inline]
    fn add_layers(
        &self,
        state: &mut UltrasawrusState,
        main: StereoSum,
        layers: &Layers,
    ) -> StereoSum {
        let step = layers.step;
        let mut whole = main;
        if layers.up > 0.0 {
            let saws = sum(&mut state.groups[UP_START..DOWN_START], &self.up, step * 2.0);
            whole = whole.plus(saws, layers.up);
        }
        if layers.down > 0.0 {
            let saws = sum(&mut state.groups[DOWN_START..], &self.down, step / 2.0);
            whole = whole.plus(saws, layers.down);
        }
        // Each saw's power is shared between the sides, and the sub's is too.
        let sub = sub_wave(state, step / 2.0) / SQRT_2;
        let sub_pair = StereoSum { left: sub, right: sub };
        whole.plus(sub_pair, layers.sub)
    }
}

impl SawSide {
    /// A one-pole high-pass.
    #[inline]
    fn cut(&mut self, input: f64, coefficient: f64) -> f64 {
        let change = (input - self.low) * coefficient / (1.0 + coefficient);
        let low = self.low + change;
        self.low = flushed(low + change);
        input - low
    }

    #[inline]
    fn driven(&mut self, input: f64, drive: f64) -> f64 {
        if drive == 0.0 {
            return input;
        }
        self.saturation.process(input * drive) * (1.0 + drive * drive).sqrt() / drive
    }
}

fn detune_stack(groups: &mut [LaneState], stack: &[Lanes], scale: f64) {
    for (state, lanes) in groups.iter_mut().zip(stack) {
        state.detune(lanes, scale as f32);
    }
}

#[inline]
fn sum(groups: &mut [LaneState], stack: &[Lanes], step: f64) -> StereoSum {
    let (mut left, mut right) = (0.0, 0.0);
    for (state, lanes) in groups.iter_mut().zip(stack) {
        let (group_left, group_right) = state.sample(lanes, step as f32, MOST_STEP as f32);
        left += group_left;
        right += group_right;
    }
    StereoSum { left: left as f64, right: right as f64 }
}

#[inline]
fn sub_wave(state: &mut UltrasawrusState, step: f64) -> f64 {
    let phase = state.sub_phase;
    let next = phase + step;
    state.sub_phase = next - next.floor();
    sine(phase)
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use super::*;
    use crate::constants::spec;
    use crate::dsp::spectrum::stray_decibels_under;
    use crate::dsp::testing::{decibels, rms, RATE, SECOND};
    use crate::synth::oscillators::{self, SampledNote};
    use crate::FULL_PERCENT;

    const MIDDLE_PITCH: f64 = 57.0;

    struct SawStereoSamples {
        left: Vec<f32>,
        right: Vec<f32>,
    }

    fn played(pairs: &[(&str, Data)], pitch: f64) -> SawStereoSamples {
        let mut spec = vec![(Data::from(spec::TYPE), spec::ULTRASAWRUS.into())];
        for (key, value) in pairs {
            spec.push(((*key).into(), value.clone()));
        }
        let part = oscillators::compiled(&Data::Map(spec), RATE);
        let mut state = OscillatorState::default();
        let (random, seconds) = (0.0, 0.0);
        part.begin(&mut state, pitch, None);
        part.free_run(&mut state, random, seconds);
        let (mut left, mut right) = (Vec::new(), Vec::new());
        for _ in 0..SECOND + SECOND {
            let sampled = part.sample(&mut state, SampledNote::unmoved(pitch));
            left.push(sampled.left as f32);
            right.push(sampled.right as f32);
        }
        SawStereoSamples { left, right }
    }

    /// How far apart the two sides are, against how loud they are.
    fn side_share(sound: &SawStereoSamples) -> f64 {
        let sides = sound.left.iter().zip(&sound.right);
        let apart: Vec<f32> = sides.map(|(left, right)| left - right).collect();
        rms(&apart) / rms(&sound.left)
    }

    #[test]
    fn width_spreads_the_saws_from_left_to_right() {
        let at = |width: &str| {
            let sound = played(&[(spec::STEREO_WIDTH, width.into())], MIDDLE_PITCH);
            side_share(&sound)
        };
        let (most_mono, least_half) = (0.000_1, 0.2);
        assert!(at(spec::MONO) < most_mono);
        assert!(at(spec::HALF) > least_half);
        assert!(at(spec::WIDE) > at(spec::HALF));
    }

    #[test]
    fn a_high_driven_note_is_clean_below_the_top_octave() {
        let (pitch, hertz, top_hertz) = (93.0, 1760, 12_000);
        let sound = played(
            &[
                (spec::SAWS, spec::SEVEN.into()),
                (spec::SPREAD, Data::whole(0)),
                (spec::STEREO_WIDTH, spec::MONO.into()),
                (spec::DRIVE, Data::whole(FULL_PERCENT)),
            ],
            pitch,
        );
        let stray = stray_decibels_under(&sound.left, SECOND, hertz, top_hertz);
        let limit = -55.0;
        assert!(stray < limit, "{stray:.1} dB");
    }

    #[test]
    fn its_loudness_stays_level_however_many_saws_and_layers() {
        let mut levels = Vec::new();
        for choice in [spec::SEVEN, spec::NINE, spec::SIXTEEN, spec::SIXTY_FOUR] {
            let sound = played(&[(spec::SAWS, choice.into())], MIDDLE_PITCH);
            levels.push(decibels(rms(&sound.left)));
        }
        for layer in [spec::OCTAVE_UP, spec::OCTAVE_DOWN, spec::SUB] {
            let sound = played(&[(layer, Data::whole(FULL_PERCENT))], MIDDLE_PITCH);
            levels.push(decibels(rms(&sound.left)));
        }
        let quietest = levels.iter().copied().fold(f64::MAX, f64::min);
        let loudest = levels.iter().copied().fold(f64::MIN, f64::max);
        let most_apart = 4.0;
        assert!(loudest - quietest < most_apart, "{levels:?}");
    }
}
