// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of Glitch1. Every hit starts at the same point of its waves, so that it always sounds the same.

use std::f64::consts::{FRAC_2_PI, FRAC_PI_2};

use llamatron_core::editing::described::HasSettings;

use super::settings::{GlitchDrumMode, GlitchDrumOscillators};
use super::waves::{SourceWaves, Span};
use super::{
    ATTACK, BEND, BEND_TIME, CURVE, DECAY, FOLD, HARMONICS, HOLD, LONGEST_BEND_MS,
    LONGEST_DECAY_MS, LONGEST_HOLD_MS, MODE, MORPH, MOST_BEND, SHORTEST_BEND_MS, SHORTEST_DECAY_MS,
    SOURCE, SPREAD,
};
use crate::dsp::oversample::Halfband;
use crate::dsp::{signed_draw, GOLDEN_GAMMA, MILLISECONDS_A_SECOND, PERCENT};
use crate::synth::oscillators::grain::{self, moved_choice, GrainState, GRAIN};
use crate::synth::oscillators::{
    frequency_of, type_move, CompiledOscillators, OscillatorModulation, OscillatorState, MOST_STEP,
};

/// A low G, about 49 Hz.
pub(crate) const PERCUSSION_PITCH: f64 = 31.0;
const TONES: usize = 6;
const OVERSAMPLING: usize = 2;
const LEVEL: f64 = 0.95;
/// Each tone's frequency as a multiple of the note's, at no Spread, at half and at full.
const HARMONIC: [f64; TONES] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
const DRUMHEAD: [f64; TONES] = [1.0, 1.59, 2.14, 2.3, 2.65, 2.92];
const CLANGING: [f64; TONES] = [1.0, 1.483, 2.546, 3.737, 5.212, 7.879];
const HALF_SPREAD: f64 = 0.5;
/// How much shorter each higher tone's decay is, at no Harmonics.
const SHORTER_EACH: f64 = 0.7;
const METAL_PUSH: f64 = 0.35;
const SHORTEST_DISTANCE: f64 = 1e-7;
const MOST_FOLD_GAIN: f64 = 6.0;
/// The share of the gauge over which Fold comes in.
const FOLD_COMES_IN: f64 = 0.15;
/// Where the attack's noise ends on its gauge, where its pop is strongest and how wide it is, and where it slows.
const NOISE_END: f64 = 0.34;
const POP_MIDDLE: f64 = 0.5;
const POP_WIDTH: f64 = 0.2;
const SLOW_START: f64 = 0.67;
const NOISE_SECONDS: f64 = 0.014;
const NOISE_LEVEL: f64 = 0.8;
const POP_SEMITONES: f64 = 30.0;
const POP_SECONDS: f64 = 0.004;
const SHORTEST_ATTACK: f64 = 0.0005;
const LONGEST_ATTACK: f64 = 0.4;
/// How steep the exponential decay is: 60 dB down at its end.
const DECAY_STEEPNESS: f64 = 6.9;
/// The share of a bend's time in which it falls to a third.
const BEND_SHARE: f64 = 0.5;
const JOIN_SECONDS: f64 = 0.002;
/// How many octaves a time moves at a Mod Matrix route's full amount.
const TIME_OCTAVES: f64 = 4.0;

pub struct GlitchDrum {
    mode: GlitchDrumMode,
    waves: &'static SourceWaves,
    harmonics: f64,
    spread: f64,
    morph: f64,
    fold: f64,
    attack: f64,
    hold: f64,
    decay: f64,
    curve: f64,
    bend: f64,
    bend_time: f64,
    grain: usize,
    rate: f64,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct GlitchDrumState {
    positions: [f64; TONES],
    last_values: [f64; TONES],
    seconds: f64,
    noise: u64,
    last_noise: f64,
    last_folded: f64,
    halfband: Halfband,
    grain: GrainState,
    last_out: f64,
    /// What is left of the hit that this one cut off.
    residue: f64,
}

/// Glitch1 from its settings, its shares as fractions and its times in seconds.
pub(crate) fn compiled(settings: &GlitchDrumOscillators, rate: f64) -> CompiledOscillators {
    let share = |percent: i64| percent as f64 / PERCENT;
    let seconds = |milliseconds: i64| milliseconds as f64 / MILLISECONDS_A_SECOND;
    CompiledOscillators::GlitchDrum(Box::new(GlitchDrum {
        mode: settings.get(&MODE),
        waves: SourceWaves::of(settings.get(&SOURCE)),
        harmonics: share(settings.get(&HARMONICS)),
        spread: share(settings.get(&SPREAD)),
        morph: share(settings.get(&MORPH)),
        fold: share(settings.get(&FOLD)),
        attack: share(settings.get(&ATTACK)),
        hold: seconds(settings.get(&HOLD)),
        decay: seconds(settings.get(&DECAY)),
        curve: share(settings.get(&CURVE)),
        bend: settings.get(&BEND) as f64,
        bend_time: seconds(settings.get(&BEND_TIME)),
        grain: grain::choice_of(settings.get(&GRAIN)),
        rate,
    }))
}

/// What the gauges are at one sample, with the Mod Matrix added, and times in seconds.
#[derive(Clone, Copy)]
struct ControlValues {
    harmonics: f64,
    spread: f64,
    morph: f64,
    fold: f64,
    attack: f64,
    hold: f64,
    decay: f64,
    curve: f64,
    bend: f64,
    bend_time: f64,
}

impl ControlValues {
    fn attack_seconds(&self) -> f64 {
        let slow = ((self.attack - SLOW_START) / (1.0 - SLOW_START)).clamp(0.0, 1.0);
        SHORTEST_ATTACK * (LONGEST_ATTACK / SHORTEST_ATTACK).powf(slow)
    }

    fn noise(&self) -> f64 {
        ((NOISE_END - self.attack) / NOISE_END).clamp(0.0, 1.0)
    }

    fn pop(&self) -> f64 {
        (1.0 - (self.attack - POP_MIDDLE).abs() / POP_WIDTH).max(0.0)
    }

    /// How loud a tone is among the others.
    fn tone_level(&self, index: usize) -> f64 {
        if index == 0 {
            return 1.0;
        }
        let reached = self.harmonics * TONES as f64 - (index - 1) as f64;
        reached.clamp(0.0, 1.0) / (index as f64 + 1.0).sqrt()
    }

    /// A tone's frequency as a multiple of the note's.
    fn tone_ratio(&self, index: usize) -> f64 {
        let (from, to, share) = if self.spread < HALF_SPREAD {
            (HARMONIC, DRUMHEAD, self.spread / HALF_SPREAD)
        } else {
            let past = (self.spread - HALF_SPREAD) / HALF_SPREAD;
            (DRUMHEAD, CLANGING, past)
        };
        from[index] + (to[index] - from[index]) * share
    }

    /// A tone's loudness some seconds into its hit.
    fn tone_envelope(&self, index: usize, seconds: f64) -> f64 {
        let attack = self.attack_seconds();
        let rising = (seconds / attack).min(1.0);
        let shortened = 1.0 + SHORTER_EACH * index as f64 * (1.0 - self.harmonics);
        let along = ((seconds - attack - self.hold) / (self.decay / shortened)).clamp(0.0, 1.0);
        let straight = 1.0 - along;
        let last = (-DECAY_STEEPNESS).exp();
        let curved = ((-DECAY_STEEPNESS * along).exp() - last) / (1.0 - last);
        rising * (straight + (curved - straight) * self.curve)
    }

    fn is_over(&self, seconds: f64) -> bool {
        seconds > self.attack_seconds() + self.hold + self.decay
    }
}

impl GlitchDrum {
    /// Starts the hit again, and lets what was sounding fade quickly.
    pub(crate) fn strike(&self, state: &mut OscillatorState) {
        let state = &mut state.glitch_drum;
        *state = GlitchDrumState {
            noise: GOLDEN_GAMMA,
            residue: state.last_out,
            last_out: state.last_out,
            ..GlitchDrumState::default()
        };
    }

    fn gauges(&self, moves: &OscillatorModulation) -> ControlValues {
        let of_type = &moves.of_type;
        let share = |base: f64, index: usize| (base + of_type[index]).clamp(0.0, 1.0);
        let time = |base: f64, index: usize, lowest: i64, highest: i64| {
            let moved = base * (of_type[index] * TIME_OCTAVES).exp2();
            moved.clamp(
                lowest as f64 / MILLISECONDS_A_SECOND,
                highest as f64 / MILLISECONDS_A_SECOND,
            )
        };
        let most_bend = MOST_BEND as f64;
        let bend = self.bend + of_type[type_move::BEND] * most_bend;
        ControlValues {
            harmonics: share(self.harmonics, type_move::HARMONICS),
            spread: share(self.spread, type_move::SPREAD),
            morph: share(self.morph, type_move::MORPH),
            fold: share(self.fold, type_move::FOLD),
            attack: share(self.attack, type_move::ATTACK),
            hold: time(self.hold, type_move::HOLD, 0, LONGEST_HOLD_MS),
            decay: time(self.decay, type_move::DECAY, SHORTEST_DECAY_MS, LONGEST_DECAY_MS),
            curve: share(self.curve, type_move::CURVE),
            bend: bend.clamp(0.0, most_bend),
            bend_time: time(
                self.bend_time,
                type_move::BEND_TIME,
                SHORTEST_BEND_MS,
                LONGEST_BEND_MS,
            ),
        }
    }

    /// One sample, and whether the hit is over.
    #[inline]
    pub(crate) fn sample(
        &self,
        state: &mut OscillatorState,
        pitch: f64,
        moves: OscillatorModulation,
    ) -> (f64, bool) {
        let state = &mut state.glitch_drum;
        let gauges = self.gauges(&moves);
        let seconds = state.seconds;
        state.seconds += 1.0 / self.rate;
        let frequency = frequency_of(pitch + moves.pitch + self.bent(&gauges, seconds));
        let step = (frequency / self.rate).min(MOST_STEP);
        let tones = self.tones(&gauges, seconds);
        let mut values = [0.0; OVERSAMPLING];
        for value in values.iter_mut() {
            let summed = self.summed(state, &tones, step / OVERSAMPLING as f64);
            *value = folded(state, summed, gauges.fold);
        }
        let tone = state.halfband.down(values[0], values[1]);
        let noise = noise_sample(state, &gauges, seconds);
        let grain_share = moves.of_type[type_move::GRAIN];
        let choice = moved_choice(self.grain, grain_share, grain::CHOICE_COUNT);
        let grained = state.grain.process(tone + noise, choice, step);
        let joined = state.residue * (-seconds / JOIN_SECONDS).exp();
        state.last_out = grained * LEVEL + joined;
        (state.last_out, gauges.is_over(seconds))
    }

    /// How far the note is bent up, in semitones.
    #[inline]
    fn bent(&self, gauges: &ControlValues, seconds: f64) -> f64 {
        let pop = gauges.pop() * POP_SEMITONES * (-seconds / POP_SECONDS).exp();
        if self.mode != GlitchDrumMode::Bent {
            return pop;
        }
        pop + gauges.bend * (-seconds / (gauges.bend_time * BEND_SHARE)).exp()
    }

    fn tones(&self, gauges: &ControlValues, seconds: f64) -> Tones {
        let mut tones = Tones { morph: gauges.morph, ..Tones::default() };
        let mut whole = 0.0;
        for index in 0..TONES {
            let level = gauges.tone_level(index);
            whole += level;
            tones.levels[index] = level * gauges.tone_envelope(index, seconds);
            tones.ratios[index] = gauges.tone_ratio(index);
        }
        for level in tones.levels.iter_mut() {
            *level /= whole.sqrt();
        }
        tones
    }

    /// The tones' sum. In Metal, each tone is pushed by how loud the next one was.
    #[inline]
    fn summed(&self, state: &mut GlitchDrumState, tones: &Tones, step: f64) -> f64 {
        let mut sum = 0.0;
        for index in 0..TONES {
            let from = state.positions[index];
            let mut to = from + (step * tones.ratios[index]).min(MOST_STEP);
            if self.mode == GlitchDrumMode::Metal {
                let neighbor = (index + 1) % TONES;
                to += METAL_PUSH * step * (1.0 + TONES as f64) * state.last_values[neighbor];
            }
            if (to - from).abs() < SHORTEST_DISTANCE {
                to = from + SHORTEST_DISTANCE;
            }
            state.positions[index] = to - to.floor();
            let is_heard = tones.levels[index] > 0.0 || self.mode == GlitchDrumMode::Metal;
            if !is_heard {
                continue;
            }
            let value = self.waves.average(tones.morph, Span { from, to });
            state.last_values[index] = value;
            sum += value * tones.levels[index];
        }
        sum
    }
}

/// How loud each tone is and its frequency as a multiple of the note's, and where among its waves.
#[derive(Clone, Copy, Default)]
struct Tones {
    levels: [f64; TONES],
    ratios: [f64; TONES],
    morph: f64,
}

#[inline]
fn noise_sample(state: &mut GlitchDrumState, gauges: &ControlValues, seconds: f64) -> f64 {
    let amount = gauges.noise();
    if amount == 0.0 {
        return 0.0;
    }
    let drawn = signed_draw(&mut state.noise, GOLDEN_GAMMA);
    let bright = drawn - state.last_noise;
    state.last_noise = drawn;
    bright * amount * NOISE_LEVEL * (-seconds / NOISE_SECONDS).exp()
}

/// Folds a value back where it passes full scale, without the aliasing of the folds.
// After "Reducing the Aliasing of Nonlinear Waveshaping Using Continuous-Time Convolution" (Parker, Zavalishin and Le
// Bivic, DAFx 2016); our own implementation.
#[inline]
fn folded(state: &mut GlitchDrumState, value: f64, fold: f64) -> f64 {
    let driven = value * (1.0 + MOST_FOLD_GAIN * fold);
    let last = state.last_folded;
    state.last_folded = driven;
    if fold == 0.0 {
        return value;
    }
    let distance = driven - last;
    let shaped = if distance.abs() < SHORTEST_DISTANCE {
        (FRAC_PI_2 * driven).sin()
    } else {
        let integral = |value: f64| -FRAC_2_PI * (FRAC_PI_2 * value).cos();
        (integral(driven) - integral(last)) / distance
    };
    value + (shaped - value) * (fold / FOLD_COMES_IN).min(1.0)
}
