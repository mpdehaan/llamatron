// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of Glitch1. Every hit starts at the same point of its waves, so that it always sounds the same.

use std::f64::consts::{FRAC_2_PI, FRAC_PI_2};

use llamatron_core::editing::described::HasSettings;

use super::settings::{GlitchDrumMode, GlitchDrumOscillators};
use super::waves::{Span, WaveSweep};
use super::{
    ATTACK, BEND, BEND_TIME, BODY, DECAY, FOLD, HARMONICS, LONGEST_BEND_MS, LONGEST_DECAY_MS, MODE,
    MOST_BEND, SHORTEST_BEND_MS, SHORTEST_DECAY_MS, SPREAD, WAVE,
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
/// How long a hit stays full at full Body, and the power of Body that its hold grows by, so that a low Body holds for a
/// few milliseconds: 13 ms at 40%.
const LONGEST_HOLD: f64 = 0.5;
const HOLD_GROWTH: i32 = 4;
/// How long after each tone Roll strikes the next, in seconds, at no Spread and at full.
const SHORTEST_GAP: f64 = 0.004;
const LONGEST_GAP: f64 = 0.03;
/// How steep the exponential decay is: 60 dB down at its end.
const DECAY_STEEPNESS: f64 = 6.9;
/// The share of a bend's time in which it falls to a third.
const BEND_SHARE: f64 = 0.5;
/// How many octaves a time moves at a Mod Matrix route's full amount.
const TIME_OCTAVES: f64 = 4.0;

pub struct GlitchDrum {
    mode: GlitchDrumMode,
    waves: &'static WaveSweep,
    wave: f64,
    harmonics: f64,
    spread: f64,
    fold: f64,
    attack: f64,
    decay: f64,
    body: f64,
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
    /// How many tones are struck so far, and when each was, in seconds into the hit.
    struck: usize,
    struck_at: [f64; TONES],
    noise: u64,
    last_noise: f64,
    last_folded: f64,
    halfband: Halfband,
    grain: GrainState,
}

/// Glitch1 from its settings, its shares as fractions and its times in seconds.
pub(crate) fn compiled(settings: &GlitchDrumOscillators, rate: f64) -> CompiledOscillators {
    let share = |percent: i64| percent as f64 / PERCENT;
    let seconds = |milliseconds: i64| milliseconds as f64 / MILLISECONDS_A_SECOND;
    CompiledOscillators::GlitchDrum(Box::new(GlitchDrum {
        mode: settings.get(&MODE),
        waves: WaveSweep::built(),
        wave: share(settings.get(&WAVE)),
        harmonics: share(settings.get(&HARMONICS)),
        spread: share(settings.get(&SPREAD)),
        fold: share(settings.get(&FOLD)),
        attack: share(settings.get(&ATTACK)),
        decay: seconds(settings.get(&DECAY)),
        body: share(settings.get(&BODY)),
        bend: settings.get(&BEND) as f64,
        bend_time: seconds(settings.get(&BEND_TIME)),
        grain: grain::choice_of(settings.get(&GRAIN)),
        rate,
    }))
}

/// What the gauges are at one sample, with the Mod Matrix added, and times in seconds.
#[derive(Clone, Copy)]
struct ControlValues {
    wave: f64,
    harmonics: f64,
    spread: f64,
    fold: f64,
    attack: f64,
    decay: f64,
    body: f64,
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

    /// How far a tone's pop bends it up some seconds after it was struck, in semitones.
    fn pop(&self, seconds: f64) -> f64 {
        let amount = (1.0 - (self.attack - POP_MIDDLE).abs() / POP_WIDTH).max(0.0);
        amount * POP_SEMITONES * (-seconds / POP_SECONDS).exp()
    }

    fn hold_seconds(&self) -> f64 {
        LONGEST_HOLD * self.body.powi(HOLD_GROWTH)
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

    /// A tone's loudness some seconds after it was struck: its fall steep at no Body, and straight at full.
    fn tone_envelope(&self, index: usize, seconds: f64) -> f64 {
        let attack = self.attack_seconds();
        let rising = (seconds / attack).min(1.0);
        let shortened = 1.0 + SHORTER_EACH * index as f64 * (1.0 - self.harmonics);
        let falling = seconds - attack - self.hold_seconds();
        let along = (falling / (self.decay / shortened)).clamp(0.0, 1.0);
        let straight = 1.0 - along;
        let last = (-DECAY_STEEPNESS).exp();
        let curved = ((-DECAY_STEEPNESS * along).exp() - last) / (1.0 - last);
        rising * (curved + (straight - curved) * self.body)
    }

    /// How long a tone sounds, in seconds, the longest of them.
    fn tone_seconds(&self) -> f64 {
        self.attack_seconds() + self.hold_seconds() + self.decay
    }
}

impl GlitchDrum {
    /// Starts the hit from silence.
    pub(crate) fn strike(&self, state: &mut OscillatorState) {
        state.glitch_drum = GlitchDrumState { noise: GOLDEN_GAMMA, ..GlitchDrumState::default() };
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
            wave: share(self.wave, type_move::WAVE),
            harmonics: share(self.harmonics, type_move::HARMONICS),
            spread: share(self.spread, type_move::SPREAD),
            fold: share(self.fold, type_move::FOLD),
            attack: share(self.attack, type_move::ATTACK),
            decay: time(self.decay, type_move::DECAY, SHORTEST_DECAY_MS, LONGEST_DECAY_MS),
            body: share(self.body, type_move::BODY),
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
        self.strike_due(state, &gauges, seconds);
        let pitch = pitch + moves.pitch + self.bent(&gauges, seconds);
        let tones = self.tones(state, &gauges, HitMoment { seconds, pitch });
        let mut values = [0.0; OVERSAMPLING];
        for value in values.iter_mut() {
            let summed = self.summed(state, &tones);
            *value = folded(state, summed / tones.peak, gauges.fold) * tones.peak;
        }
        let tone = state.halfband.down(values[0], values[1]);
        let noise = noise_sample(state, &gauges, seconds);
        let grain_share = moves.of_type[type_move::GRAIN];
        let choice = moved_choice(self.grain, grain_share, grain::CHOICE_COUNT);
        let grained = state.grain.process(tone + noise, choice, tones.steps[0]);
        let since_last = seconds - state.struck_at[TONES - 1];
        let is_over = state.struck == TONES && since_last > gauges.tone_seconds();
        (grained * LEVEL, is_over)
    }

    /// Strikes each tone whose time has come: every one as the hit starts, or in Roll each a gap after the one before.
    #[inline]
    fn strike_due(&self, state: &mut GlitchDrumState, gauges: &ControlValues, seconds: f64) {
        while state.struck < TONES {
            let is_first = state.struck == 0;
            if !is_first && seconds < state.struck_at[state.struck - 1] + self.strike_gap(gauges) {
                return;
            }
            state.struck_at[state.struck] = seconds;
            state.struck += 1;
        }
    }

    /// How long after each tone the next is struck, in seconds.
    fn strike_gap(&self, gauges: &ControlValues) -> f64 {
        if self.mode != GlitchDrumMode::Roll {
            return 0.0;
        }
        SHORTEST_GAP * (LONGEST_GAP / SHORTEST_GAP).powf(gauges.spread)
    }

    /// How far the whole hit is bent up, in semitones.
    #[inline]
    fn bent(&self, gauges: &ControlValues, seconds: f64) -> f64 {
        if self.mode != GlitchDrumMode::Bent {
            return 0.0;
        }
        gauges.bend * (-seconds / (gauges.bend_time * BEND_SHARE)).exp()
    }

    /// Every tone struck so far, each its attack and its fall counted from its own strike.
    fn tones(&self, state: &GlitchDrumState, gauges: &ControlValues, moment: HitMoment) -> Tones {
        let peak = self.waves.peak(gauges.wave);
        let mut tones = Tones { wave: gauges.wave, peak, ..Tones::default() };
        let whole: f64 = (0..TONES).map(|index| gauges.tone_level(index)).sum();
        for index in 0..state.struck {
            let seconds = moment.seconds - state.struck_at[index];
            let level = gauges.tone_level(index);
            if level > 0.0 {
                tones.levels[index] = level * gauges.tone_envelope(index, seconds);
            }
            tones.ratios[index] = gauges.tone_ratio(index);
            let is_struck_with_last =
                index > 0 && state.struck_at[index] == state.struck_at[index - 1];
            tones.steps[index] = if is_struck_with_last {
                tones.steps[index - 1]
            } else {
                let frequency = frequency_of(moment.pitch + gauges.pop(seconds));
                (frequency / self.rate).min(MOST_STEP)
            };
        }
        for level in tones.levels.iter_mut() {
            *level /= whole.sqrt();
        }
        tones
    }

    /// The tones' sum. In Metal, each tone is pushed by how loud the next one was.
    #[inline]
    fn summed(&self, state: &mut GlitchDrumState, tones: &Tones) -> f64 {
        let mut sum = 0.0;
        for index in 0..state.struck {
            let step = tones.steps[index] / OVERSAMPLING as f64;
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
            let value = self.waves.average(tones.wave, Span { from, to });
            state.last_values[index] = value;
            sum += value * tones.levels[index];
        }
        sum
    }
}

/// A moment of a hit: how far into it, in seconds, and the note's pitch then.
#[derive(Clone, Copy)]
struct HitMoment {
    seconds: f64,
    pitch: f64,
}

/// How loud each tone is, how much of a cycle the note moves in a sample as the tone hears it, and the tone's frequency
/// as a multiple of the note's; and where in the sweep of waves they all are, and how far the wave there reaches, which
/// the Fold takes as full scale, so that it never folds a thin pulse away.
#[derive(Clone, Copy, Default)]
struct Tones {
    levels: [f64; TONES],
    steps: [f64; TONES],
    ratios: [f64; TONES],
    wave: f64,
    peak: f64,
}

/// The attack's noise: a burst with each tone struck, as loud as the tone, the loudest of them heard.
#[inline]
fn noise_sample(state: &mut GlitchDrumState, gauges: &ControlValues, seconds: f64) -> f64 {
    let amount = gauges.noise();
    if amount == 0.0 {
        return 0.0;
    }
    let drawn = signed_draw(&mut state.noise, GOLDEN_GAMMA);
    let bright = drawn - state.last_noise;
    state.last_noise = drawn;
    let burst = |index: usize| {
        let since = seconds - state.struck_at[index];
        gauges.tone_level(index) * (-since / NOISE_SECONDS).exp()
    };
    let loudest = (0..state.struck).map(burst).fold(0.0, f64::max);
    bright * amount * NOISE_LEVEL * loudest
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
