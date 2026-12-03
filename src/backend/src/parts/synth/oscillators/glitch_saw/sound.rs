// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of Glitch Saw. One wave and its low end stay whole under everything that the gauges destroy. The waves and
//! Shred run at four times the rate.

use llamatron_names::spec;
use rmpv::Value;

use super::envelope::{Hit, HitState};
use super::squelch::SquelchState;
use super::waves::{FoldedWave, Wave};
use super::{ENVELOPE, ENV_MOD, FOLD_OVER_DIVISOR};
use crate::dsp::cutoff::octaves_ratio;
use crate::dsp::one_pole::OnePoleHighpass;
use crate::dsp::oversample::Halfband;
use crate::dsp::{flushed, GOLDEN_GAMMA, SQUARED};
use crate::parts::synth::oscillators::grain::{self, moved_choice, GrainState};
use crate::parts::synth::oscillators::{
    free_phase, frequency_of, type_move, Moves, OscillatorPart, OscillatorState, MOST_STEP,
};
use crate::parts::Setting;
use crate::protocol::values::{number, truth, word};

const SAWS: usize = 6;
const OVERSAMPLING: usize = 4;
/// How often the blur's movement is worked out, in samples.
const BLUR_SAMPLES: usize = 16;
/// How far each saw is out of tune at full Blur, in cents, and which play an octave down. The first is in tune.
const CENTS: [f64; SAWS] = [0.0, 31.0, -34.0, 17.0, -21.0, 12.0];
const OCTAVES: [f64; SAWS] = [1.0, 1.0, 1.0, 1.0, 0.5, 0.5];
const CENTS_AN_OCTAVE: f64 = 1200.0;
/// How loud the other saws are at no Blur, and how much louder at full Blur.
const LEAST_OTHERS: f64 = 0.35;
const MORE_OTHERS: f64 = 0.65;
const SWAY_CENTS: f64 = 9.0;
const SLOWEST_SWAY_HERTZ: f64 = 0.6;
const SWAY_RANGE_HERTZ: f64 = 3.2;
const BENT_SEMITONES: f64 = 24.0;
const BENT_SECONDS: f64 = 0.028;
const METAL_RATIO: f64 = std::f64::consts::SQRT_2;
const METAL_PUSH: f64 = 0.5;
/// The shortest distance that an average is taken over, in cycles.
const SHORTEST_DISTANCE: f64 = 1e-7;
/// The low end that stays whole: how far over the note it reaches, and how loud it is.
const BODY_REACH: f64 = 2.2;
const BODY_LEVEL: f64 = 0.8;
const BODY_STAGES: usize = 2;
/// A seed's bits are shifted by these so that they are a plain number.
const SEED_SHIFT: u32 = 2;
/// What Shred does: how much it turns the sound up, how much more the middle, and where the middle starts.
const MOST_SHRED_GAIN: f64 = 9.0;
const MIDDLE_GAIN: f64 = 1.4;
const MIDDLE_HERTZ: f64 = 320.0;
const CLIP_GAIN: f64 = 2.2;
const DIRT_LEVEL: f64 = 0.62;
const LAST_GAIN: f64 = 1.5;
const LEVEL: f64 = 0.85;
const WRAP_WIDTH: f64 = 2.0;
/// How many octaves over the note Low pass reaches.
const LOW_PASS_OCTAVES: f64 = 8.5;
const OFFSET_HERTZ: f64 = 12.0;
const LEAST_FOLD_OVER: f64 = 1.0;
const MOST_FOLD_OVER: f64 = 8.0;
const FILTER_STARTS_ON: bool = true;
const ENVELOPE_STARTS_ON: bool = true;
/// The place on the envelope's gauge where it stays at its full level.
const FULLY_ON: f64 = 1.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Normal,
    Bent,
    Metal,
}

pub struct GlitchSaw {
    mode: Mode,
    wave: Wave,
    fold_over: f64,
    blur: f64,
    shred: f64,
    filter_is_on: bool,
    low_pass: f64,
    envelope: f64,
    env_mod: f64,
    grain: usize,
    rate: f64,
    seed: u64,
}

#[derive(Clone, Copy, Default)]
pub struct GlitchSawState {
    positions: [f64; SAWS],
    /// How much faster or slower than the note each saw runs.
    speeds: [f64; SAWS],
    until_blur: usize,
    seconds: f64,
    note_seed: u64,
    last_sum: f64,
    last_wrapped: f64,
    middle: f64,
    body: [f64; BODY_STAGES],
    first_down: Halfband,
    second_down: Halfband,
    squelch: SquelchState,
    offset_filter: Option<OnePoleHighpass>,
    grain: GrainState,
    hit: HitState,
}

/// What the gauges are at one sample, with the Mod Matrix and Env Mod added.
#[derive(Clone, Copy)]
struct Gauges {
    fold_over: f64,
    blur: f64,
    shred: f64,
    low_pass: f64,
}

pub fn compiled(spec: &Value, rate: f64) -> OscillatorPart {
    let mode = match word(spec, spec::MODE, spec::NORMAL) {
        spec::BENT => Mode::Bent,
        spec::METAL => Mode::Metal,
        _ => Mode::Normal,
    };
    let of = |setting: &Setting| number(spec, setting.key, setting.default_read().unwrap_or(0.0));
    OscillatorPart::GlitchSaw(Box::new(GlitchSaw {
        mode,
        wave: Wave::named(word(spec, spec::SOURCE, spec::SQUARE)),
        fold_over: of(&super::FOLD_OVER) / FOLD_OVER_DIVISOR as f64,
        blur: of(&super::BLUR),
        shred: of(&super::SHRED),
        filter_is_on: truth(spec, spec::SQUELCH, FILTER_STARTS_ON),
        low_pass: of(&super::LOW_PASS),
        envelope: if truth(spec, spec::ENVELOPE_ON, ENVELOPE_STARTS_ON) {
            of(&ENVELOPE)
        } else {
            FULLY_ON
        },
        env_mod: of(&ENV_MOD),
        grain: grain::choice_in(spec),
        rate,
        seed: 1,
    }))
}

impl GlitchSaw {
    pub fn seed(&mut self, seed: u64) {
        self.seed = seed;
    }

    /// Whether a note rings past its end.
    pub fn rings_out(&self) -> bool {
        self.envelope < 1.0
    }

    pub fn begin(&self, state: &mut OscillatorState, pitch: f64) {
        let state = &mut state.glitch_saw;
        state.note_seed = pitch.to_bits() ^ self.seed.wrapping_mul(GOLDEN_GAMMA);
        state.speeds = OCTAVES;
    }

    pub fn free_run(&self, state: &mut OscillatorState, random: f64) {
        for (index, position) in state.glitch_saw.positions.iter_mut().enumerate() {
            *position = free_phase(random, index);
        }
    }

    pub fn strike(&self, state: &mut OscillatorState) {
        state.glitch_saw.hit.strike();
        state.glitch_saw.seconds = 0.0;
    }

    fn gauges(&self, moves: &Moves, env_mod: f64) -> Gauges {
        let moved = |base: f64, index: usize| {
            let wanted = base + moves.of_type[index] + env_mod;
            wanted.clamp(0.0, 1.0)
        };
        let range = MOST_FOLD_OVER - LEAST_FOLD_OVER;
        let fold_over = self.fold_over + moves.of_type[type_move::FOLD_OVER] * range;
        Gauges {
            fold_over: fold_over.clamp(LEAST_FOLD_OVER, MOST_FOLD_OVER),
            blur: moved(self.blur, type_move::BLUR),
            shred: moved(self.shred, type_move::SHRED),
            low_pass: moved(self.low_pass, type_move::LOW_PASS),
        }
    }

    /// One sample, and whether the hit is over.
    #[inline]
    pub fn sample(&self, state: &mut OscillatorState, pitch: f64, moves: Moves) -> (f64, bool) {
        let state = &mut state.glitch_saw;
        let hit = self.hit(&moves);
        let level = state.hit.next(hit, self.rate);
        let gauges = self.gauges(&moves, self.env_mod(&moves, hit, level));
        let mut sounded = pitch + moves.pitch;
        if self.mode == Mode::Bent {
            sounded += BENT_SEMITONES * (-state.seconds / BENT_SECONDS).exp();
        }
        state.seconds += 1.0 / self.rate;
        let step = (frequency_of(sounded) / self.rate).min(MOST_STEP);
        self.move_blur(state, gauges.blur);
        let wave = self.oversampled(state, gauges, step / OVERSAMPLING as f64);
        let centered = state
            .offset_filter
            .get_or_insert_with(|| OnePoleHighpass::new(OFFSET_HERTZ, self.rate))
            .process(wave);
        let filtered = if self.filter_is_on {
            let share = step * octaves_ratio(gauges.low_pass * LOW_PASS_OCTAVES);
            state.squelch.process(centered, share)
        } else {
            centered
        };
        let grain_share = moves.of_type[type_move::GRAIN];
        let choice = moved_choice(self.grain, grain_share, grain::CHOICE_COUNT);
        let out = state.grain.process(filtered, choice, step);
        (out * level * LEVEL, state.hit.is_over(hit))
    }

    fn hit(&self, moves: &Moves) -> Hit {
        if !self.rings_out() {
            return Hit::at(self.envelope);
        }
        let just_under_on = 0.999;
        let moved = self.envelope + moves.of_type[type_move::ENVELOPE];
        Hit::at(moved.clamp(0.0, just_under_on))
    }

    fn env_mod(&self, moves: &Moves, hit: Hit, level: f64) -> f64 {
        if hit.is_on {
            return 0.0;
        }
        let amount = self.env_mod + moves.of_type[type_move::ENV_MOD] * WRAP_WIDTH;
        amount.clamp(-1.0, 1.0) * level
    }

    /// Each saw is out of tune by its own amount, and sways around it in a pattern that the instrument and the note
    /// decide.
    fn move_blur(&self, state: &mut GlitchSawState, blur: f64) {
        if state.until_blur > 0 {
            state.until_blur -= 1;
            return;
        }
        state.until_blur = BLUR_SAMPLES - 1;
        let seed = f64::from_bits(state.note_seed >> SEED_SHIFT);
        for index in 1..SAWS {
            let speed = SLOWEST_SWAY_HERTZ + SWAY_RANGE_HERTZ * free_phase(seed, index);
            let start = free_phase(seed, index + SAWS);
            let turn = std::f64::consts::TAU * (speed * state.seconds + start);
            let cents = blur * (CENTS[index] + SWAY_CENTS * turn.sin());
            state.speeds[index] = OCTAVES[index] * (cents / CENTS_AN_OCTAVE).exp2();
        }
    }

    #[inline]
    fn oversampled(&self, state: &mut GlitchSawState, gauges: Gauges, step: f64) -> f64 {
        let wave = FoldedWave::new(self.wave, gauges.fold_over);
        let whole = FoldedWave::new(self.wave, LEAST_FOLD_OVER);
        let others = LEAST_OTHERS + MORE_OTHERS * gauges.blur;
        let coefficient = std::f64::consts::PI * step * BODY_REACH * 2.0;
        let middle_share = std::f64::consts::TAU * MIDDLE_HERTZ / (self.rate * OVERSAMPLING as f64);
        let mut values = [0.0; OVERSAMPLING];
        for value in values.iter_mut() {
            let from = state.positions[0];
            let body = whole.average(from, from + step);
            let summed = self.summed(state, wave, Layers { step, others });
            state.body[0] += (body - state.body[0]) * coefficient.min(1.0);
            state.body[1] += (state.body[0] - state.body[1]) * coefficient.min(1.0);
            state.middle += (summed - state.middle) * middle_share;
            let dirt = shredded(state, summed, gauges.shred);
            *value = (LAST_GAIN * (state.body[1] * BODY_LEVEL + dirt * DIRT_LEVEL)).tanh();
        }
        for kept in state.body.iter_mut() {
            *kept = flushed(*kept);
        }
        let [first, second, third, fourth] = values;
        let earlier = state.first_down.down(first, second);
        let later = state.first_down.down(third, fourth);
        state.second_down.down(earlier, later)
    }

    /// The waves' sum. In Metal, the first wave pushes the others, which are out of tune with it.
    #[inline]
    fn summed(&self, state: &mut GlitchSawState, wave: FoldedWave, layers: Layers) -> f64 {
        let is_metal = self.mode == Mode::Metal;
        let push = if is_metal {
            METAL_PUSH * layers.step * state.last_sum
        } else {
            0.0
        };
        let ratio = if is_metal { METAL_RATIO } else { 1.0 };
        let mut sum = 0.0;
        for index in 0..SAWS {
            let from = state.positions[index];
            let mut to = from + layers.step * state.speeds[index];
            if index > 0 {
                to = from + layers.step * state.speeds[index] * ratio + push;
            }
            if (to - from).abs() < SHORTEST_DISTANCE {
                to = from + SHORTEST_DISTANCE;
            }
            let level = if index == 0 { 1.0 } else { layers.others };
            sum += wave.average(from, to) * level;
            state.positions[index] = to - to.floor();
        }
        state.last_sum = sum;
        sum / (1.0 + layers.others * ((SAWS - 1) as f64).sqrt())
    }
}

/// How much of a cycle passes in a step, and how loud the saws after the first are.
#[derive(Clone, Copy)]
struct Layers {
    step: f64,
    others: f64,
}

/// Turns the sound up, its middle most, wraps it and clips it.
#[inline]
fn shredded(state: &mut GlitchSawState, value: f64, shred: f64) -> f64 {
    let pushed = value + (value - state.middle) * MIDDLE_GAIN * shred;
    let torn = torn(state, pushed * (1.0 + MOST_SHRED_GAIN * shred * shred));
    let clipped = (torn * (1.0 + CLIP_GAIN * shred)).clamp(-1.0, 1.0);
    torn + (clipped - torn) * shred
}

/// Wraps a value from -1 to 1, without the aliasing of its jumps.
// After "Reducing the Aliasing of Nonlinear Waveshaping Using Continuous-Time Convolution" (Parker, Zavalishin and Le
// Bivic, DAFx 2016); our own implementation.
#[inline]
fn torn(state: &mut GlitchSawState, value: f64) -> f64 {
    let last = state.last_wrapped;
    state.last_wrapped = value;
    let distance = value - last;
    if distance.abs() < SHORTEST_DISTANCE {
        return wrapped((value + last) / WRAP_WIDTH);
    }
    let half = |value: f64| wrapped(value).powi(SQUARED) / WRAP_WIDTH;
    (half(value) - half(last)) / distance
}

#[inline]
fn wrapped(value: f64) -> f64 {
    value - WRAP_WIDTH * (value / WRAP_WIDTH).round()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::spectrum::harmonic_decibels;
    use crate::dsp::testing::{decibels, rms, RATE, SECOND};
    use crate::parts::synth::oscillators::{self, SampledNote};

    /// A low A, at a whole number of hertz.
    const HERTZ: usize = 55;
    const PITCH: f64 = 33.0;

    fn played(pairs: &[(&str, Value)]) -> Vec<f32> {
        let mut spec = vec![
            (Value::from(spec::TYPE), spec::GLITCH_SAW.into()),
            (spec::ENVELOPE.into(), 1.0.into()),
            (spec::ENV_MOD.into(), 0.0.into()),
        ];
        for (key, value) in pairs {
            spec.push(((*key).into(), value.clone()));
        }
        let part = oscillators::compiled(&Value::Map(spec), RATE);
        let mut state = OscillatorState::default();
        part.begin(&mut state, PITCH);
        part.free_run(&mut state, 0.0, 0.0);
        (0..SECOND + SECOND)
            .map(|_| part.sample(&mut state, SampledNote::unmoved(PITCH)).left as f32)
            .collect()
    }

    /// The share of the energy under twice the note's frequency, in decibels.
    fn low_end_decibels(samples: &[f32]) -> f64 {
        let mut low = [0.0_f64, 0.0];
        let coefficient = std::f64::consts::TAU * (HERTZ * 2) as f64 / RATE;
        let kept: Vec<f32> = samples
            .iter()
            .map(|sample| {
                low[0] += (*sample as f64 - low[0]) * coefficient;
                low[1] += (low[0] - low[1]) * coefficient;
                low[1] as f32
            })
            .collect();
        decibels(rms(&kept) / rms(samples))
    }

    #[test]
    fn it_is_loud_and_keeps_its_low_end_wherever_blur_and_shred_stand() {
        let (quietest, least_low_end) = (-16.0, -14.0);
        let half = 0.5;
        for blur in [0.0, half, 1.0] {
            for shred in [0.0, half, 1.0] {
                let samples = played(&[(spec::BLUR, blur.into()), (spec::SHRED, shred.into())]);
                let loudness = decibels(rms(&samples));
                let low_end = low_end_decibels(&samples);
                assert!(loudness > quietest, "{blur} {shred}: {loudness:.1} dB");
                assert!(low_end > least_low_end, "{blur} {shred}: {low_end:.1} dB");
            }
        }
    }

    #[test]
    fn the_filter_has_a_peak_and_off_lets_everything_through() {
        let half = 0.5;
        let on = played(&[(spec::LOW_PASS, half.into())]);
        let off = played(&[(spec::SQUELCH, false.into())]);
        let high_harmonic = 40;
        let brightness = |samples: &[f32]| harmonic_decibels(samples, SECOND, HERTZ, high_harmonic);
        assert!(brightness(&off) > brightness(&on));
    }

    #[test]
    fn every_playing_is_the_same() {
        assert!(played(&[]) == played(&[]));
    }
}
