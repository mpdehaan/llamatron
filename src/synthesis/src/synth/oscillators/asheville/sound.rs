// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asheville's oscillators, after the classic three-oscillator ladder monosynth of the 1970s: three free-running
//! oscillators, each its footage, its wave and its tuning, mixed into a mixer that overloads as it is turned up and that
//! the output may be looped back into (Feedback), and a white noise source of its own in the mix. Each oscillator is also
//! a Mod Matrix source, Osc 1 to Osc 3, sounding or not, so that one can be an LFO or an audio-rate modulator of another. Model Classic switches each oscillator among the panel's six waves and a sine; Continuous sweeps one Shape from triangle
//! through saw and square to a narrow pulse, as the later models do. Drift wanders each oscillator's tuning slowly, its
//! own way, and Character sets how settled the instrument is: Warm, Cold Start (wandering further for its first half
//! minute, as if just switched on) or Worn (beating more and slipping flat high up). Ring is a mixer channel of its own,
//! Osc 1 times Osc 2, the clangorous sum and difference tones of a ring modulator; Snap pulls each oscillator's Tune
//! toward unison, fifths and octaves, after the detuning curve of Plaits' virtual-analog engine (Emilie Gillet, MIT).
//! Beyond the original, each oscillator has a Sine among its waves, and a Sub, a square one or two octaves under it,
//! mixed in at a Sub level of its own.
//!
//! Each wave is made from its oscillator's phase and smoothed at its jumps by a two-sample polyBLEP, after stmlib's
//! ThisBlepSample and NextBlepSample (stmlib/dsp/polyblep.h) and the variable-shape oscillator of Mutable Instruments'
//! Plaits (plaits/dsp/oscillator/variable_shape_oscillator.h), both by Emilie Gillet, MIT; the implementation here is our
//! own.

use std::f64::consts::TAU;

use llamatron_core::editing::described::HasSettings;

use super::settings::AshevilleOscillators;
use super::{
    CHARACTER, DRIFT, FEEDBACK, FEEDBACK_ON, LOW_RANGE, NOISE_LEVEL, OSCILLATORS, RING, TUNE_SNAP,
};
use crate::dsp::blep::{pulse, saw, sine, triangle};
use crate::dsp::{
    signed_draw, CENTS_A_SEMITONE, GOLDEN_GAMMA, HALF, NOISE_SEED_SCALE, PERCENT, TENTHS_A_CENT,
    TWICE, UNIFORM_VARIANCE_DIVISOR,
};
use crate::synth::oscillators::{frequency_of, OscillatorState, SampledNote};

/// How many oscillators Asheville has, and the slow wanderings of each.
pub(crate) const OSCILLATOR_COUNT: usize = 3;
const WANDERINGS: usize = 2;
/// The smooth step's curve, three times the square less twice the cube.
const SMOOTH_SQUARE: f64 = 3.0;
const SMOOTH_CUBE: f64 = 2.0;
/// The thirds of the continuous Shape: triangle to saw, saw to square, square to narrow pulse.
const SHAPE_THIRDS: f64 = 3.0;
/// The slower wandering's share of Drift, and the faster's.
const SLOWER_WANDERING: f64 = 0.6;
const FASTER_WANDERING: f64 = 0.4;
/// The lowest of an oscillator's subs, two octaves under it.
const LOWEST_SUB: f64 = 2.0;

/// The waves of the panel: triangle, the shark tooth (between triangle and saw), saw, reverse saw (Osc 3's), square, and
/// the wide and narrow pulses; and, beyond the original, a sine.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Wave {
    Sine,
    Triangle,
    SharkTooth,
    Saw,
    ReverseSaw,
    Square,
    WidePulse,
    NarrowPulse,
}

/// The wide and narrow pulses' widths, as shares of a cycle, the original panel's.
const WIDE_WIDTH: f64 = 0.32;
const NARROW_WIDTH: f64 = 0.16;
/// How far a pulse's width may be moved, never to nothing.
const NARROWEST: f64 = 0.02;
const WIDEST: f64 = 0.98;
/// Each oscillator's level at full Mix, so that three at full drive the mixer into its overload.
const MIX_GAIN: f64 = 0.5;
/// How hard the mixer's overload saturates, and how far Feedback's loop at full turns the output back into it.
const MIXER_PUSH: f64 = 1.2;
const MOST_FEEDBACK: f64 = 1.5;
/// Drift at full: how far, in cents, each oscillator wanders, and the slow rates its two wanderings run at, each
/// oscillator a little faster or slower than the next; how far each sits off its tuning for good, as its parts put it;
/// and how much it jitters from cycle to cycle, in cents, and how fast that jitter moves.
const MOST_DRIFT_CENTS: f64 = 12.0;
const DRIFT_RATES: [f64; 2] = [0.071, 0.23];
const DRIFT_RATE_SPREAD: [f64; 2] = [0.13, 0.17];
const MOST_SPREAD_CENTS: f64 = 6.0;
const MOST_JITTER_CENTS: f64 = 0.6;
const JITTER_HERTZ: f64 = 30.0;
/// Cold Start's extra wandering, in cents, and how long it takes to settle, in seconds since the instrument began.
const COLD_CENTS: f64 = 25.0;
const COLD_SETTLING_SECONDS: f64 = 12.0;
/// Worn: each oscillator's fixed mistuning, in cents, and how much it slips flat a semitone above the slipping point.
const WORN_CENTS: [f64; 3] = [0.0, 3.5, -4.5];
const WORN_SLIP_FROM: f64 = 72.0;
const WORN_SLIP_CENTS: f64 = 0.6;
/// The slowest an oscillator that is not heard runs, as a Mod Matrix source alone it need not keep to hearing.
const SLOWEST_UNHEARD_HERTZ: f64 = 0.01;
/// The noise's level against an oscillator's at full Mix.
const NOISE_GAIN: f64 = 0.5;
const MOST_STEP: f64 = 0.45;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Character {
    Warm,
    ColdStart,
    Worn,
}

/// One oscillator: its footage as semitones from the note, its wave or its continuous shape, its tuning in cents, its
/// level and whether it sounds.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Oscillator {
    pub(crate) range: f64,
    pub(crate) wave: Wave,
    pub(crate) shape: f64,
    pub(crate) cents: f64,
    pub(crate) mix: f64,
    pub(crate) on: bool,
    /// How many octaves under the oscillator its sub sounds, 0 for none, and its level in the mix, whatever the
    /// oscillator's.
    pub(crate) sub: u32,
    pub(crate) sub_level: f64,
    /// Where its Speed is an LFO's, the rate in hertz it runs at whatever the note, as a modulator; None where it plays
    /// the note at its Range.
    pub(crate) hertz: Option<f64>,
}

/// Asheville's oscillators as a patch compiles them.
#[derive(Clone, Debug)]
pub struct Asheville {
    pub(crate) oscillators: [Oscillator; OSCILLATOR_COUNT],
    pub(crate) continuous: bool,
    pub(crate) character: Character,
    pub(crate) drift: f64,
    pub(crate) feedback: f64,
    /// The white noise's level in the mix, 0 for none.
    pub(crate) noise: f64,
    /// The ring modulator's level in the mix, Osc 1 times Osc 2, 0 for none.
    pub(crate) ring: f64,
    /// Whether each oscillator's Tune is pulled toward unison, fifths and octaves.
    pub(crate) snap: bool,
    /// What makes the instrument's oscillators a set of their own, seeded by the instrument: where each sits off its
    /// tuning, from -1 to 1 of the most, and where each of its two slow wanderings stands, in turns.
    pub(crate) spread: [f64; OSCILLATOR_COUNT],
    pub(crate) wander_phases: [[f64; WANDERINGS]; OSCILLATOR_COUNT],
}

/// The intervals Snap pulls a Tune toward, in cents either way: unison, a fifth, an octave, an octave and a fifth, two
/// octaves; and how near, in cents, a Tune must be to be pulled.
const SNAP_TARGETS: [f64; 5] = [0.0, 700.0, 1200.0, 1900.0, 2400.0];
const SNAP_REACH: f64 = 100.0;

/// A Tune pulled toward its nearest snapping interval, wholly at it and less so further away, along a smoothstep so that
/// the Tune never jumps.
// After the detuning curve of Plaits' VirtualAnalogEngine::ComputeDetuning (plaits/dsp/engine/virtual_analog_engine.cc,
// Emilie Gillet, MIT), which flattens its knob near those intervals; the implementation here is our own.
fn snapped(cents: f64) -> f64 {
    let sign = cents.signum();
    let size = cents.abs();
    let target = SNAP_TARGETS
        .iter()
        .copied()
        .min_by(|a, b| (size - a).abs().total_cmp(&(size - b).abs()))
        .unwrap_or(0.0);
    let away = (size - target) / SNAP_REACH;
    if away.abs() >= 1.0 {
        return cents;
    }
    let smooth = away.abs() * away.abs() * (SMOOTH_SQUARE - SMOOTH_CUBE * away.abs());
    sign * (target + away.signum() * smooth * SNAP_REACH)
}

/// Each footage's distance from the note in half steps: 8' plays the note, each halving of the pipe an octave up, and
/// LO, Osc 3's range for an LFO, four octaves under.
const FOOTAGE_HALF_STEPS: [(i64, f64); 6] =
    [(LOW_RANGE, -48.0), (32, -24.0), (16, -12.0), (8, 0.0), (4, 12.0), (2, 24.0)];

/// A percentage as a share of full, held from none to all.
fn share(percent: i64) -> f64 {
    (percent as f64 / PERCENT).clamp(0.0, 1.0)
}

/// One oscillator as its settings set it: its footage in half steps from the note, or the hertz of its Rate at an LFO's
/// Speed; its wave or shape; its Tune with its Fine; its level in the mix; its sub and the sub's level; and whether it
/// sounds.
fn oscillator(settings: &AshevilleOscillators, place: usize) -> Oscillator {
    let own = &OSCILLATORS[place];
    let footage = settings.get(&own.range);
    let range = FOOTAGE_HALF_STEPS
        .iter()
        .find(|(feet, _)| *feet == footage)
        .map_or(0.0, |(_, half_steps)| *half_steps);
    // At an LFO's Speed the oscillator runs at its Rate's hertz whatever the note.
    let hertz = settings.runs_as_lfo(place).then(|| settings.rate_hertz(place));
    let cents = settings.get(&own.tune) as f64 + settings.get(&own.fine) as f64 / TENTHS_A_CENT;
    Oscillator {
        range,
        wave: settings.get(&own.wave),
        shape: share(settings.get(&own.shape)),
        cents,
        mix: share(settings.get(&own.mix)),
        on: settings.get(&own.on),
        sub: (settings.get(&own.sub) as f64).clamp(0.0, LOWEST_SUB) as u32,
        sub_level: share(settings.get(&own.sub_level)),
        hertz,
    }
}

/// Asheville from its settings: its three oscillators, its Model and Character, and its panel's Noise, Ring, Snap,
/// Drift and Feedback, the knobs as shares, Feedback none while it is off.
pub(crate) fn compiled(settings: &AshevilleOscillators) -> Asheville {
    let oscillators = std::array::from_fn(|place| oscillator(settings, place));
    let feedback = if settings.get(&FEEDBACK_ON) { share(settings.get(&FEEDBACK)) } else { 0.0 };
    let mut asheville = Asheville {
        oscillators,
        continuous: settings.is_continuous(),
        character: settings.get(&CHARACTER),
        drift: share(settings.get(&DRIFT)),
        feedback,
        noise: share(settings.get(&NOISE_LEVEL)),
        ring: share(settings.get(&RING)),
        snap: settings.get(&TUNE_SNAP),
        spread: [0.0; OSCILLATOR_COUNT],
        wander_phases: [[0.0; WANDERINGS]; OSCILLATOR_COUNT],
    };
    // The instrument seeds its own set when it is placed; until then, the first set.
    asheville.seed(0);
    asheville
}

/// White noise from -1 to 1, a xorshift a sample, its state the voice's own.
#[inline]
fn white(state: &mut u64) -> f64 {
    signed_draw(state, GOLDEN_GAMMA)
}

/// One classic wave at a place in its cycle, its pulse widths moved by the Mod Matrix's Pulse width.
#[inline]
fn classic(wave: Wave, place: f64, step: f64, width_moved: f64) -> f64 {
    let width = |base: f64| (base + width_moved).clamp(NARROWEST, WIDEST);
    match wave {
        Wave::Sine => sine(place),
        Wave::Triangle => triangle(place, step),
        Wave::SharkTooth => 0.5 * (triangle(place, step) + saw(place, step)),
        Wave::Saw => saw(place, step),
        Wave::ReverseSaw => -saw(place, step),
        Wave::Square => pulse(place, step, width(HALF)),
        Wave::WidePulse => pulse(place, step, width(WIDE_WIDTH)),
        Wave::NarrowPulse => pulse(place, step, width(NARROW_WIDTH)),
    }
}

/// The continuous Shape at a place: triangle at 0, saw at a third, square at two thirds and a narrow pulse at its top,
/// faded between each and the next.
#[inline]
fn continuous(shape: f64, place: f64, step: f64, width_moved: f64) -> f64 {
    let third = 1.0 / SHAPE_THIRDS;
    if shape < third {
        let along = shape / third;
        triangle(place, step) * (1.0 - along) + saw(place, step) * along
    } else if shape < 2.0 * third {
        let along = (shape - third) / third;
        saw(place, step) * (1.0 - along)
            + pulse(place, step, (HALF + width_moved).clamp(NARROWEST, WIDEST)) * along
    } else {
        let along = (shape - 2.0 * third) / third;
        let width = HALF + (NARROW_WIDTH - HALF) * along + width_moved;
        pulse(place, step, width.clamp(NARROWEST, WIDEST))
    }
}

impl Asheville {
    /// Ready a voice's oscillators as a note begins: each at a phase of its own, as free-running oscillators never start
    /// a note together.
    pub(crate) fn begin(&self, state: &mut OscillatorState, random: f64) {
        for (place, phase) in state.phases.iter_mut().enumerate() {
            *phase = crate::synth::oscillators::free_phase(random, place);
            // A sub is its oscillator divided down, so that it switches only where its oscillator's cycle begins: it
            // starts where its own slower cycle stands when its oscillator's stands at this phase.
            let octaves_down = self.oscillators.get(place).map_or(0, |oscillator| oscillator.sub);
            state.sub_phases[place] = *phase / f64::from(1u32 << octaves_down);
        }
        state.noise_state = ((random + 1.0) * NOISE_SEED_SCALE) as u64 + 1;
        state.jitter_noise = state.noise_state.wrapping_mul(GOLDEN_GAMMA) | 1;
        state.jitter = [0.0; OSCILLATOR_COUNT];
    }

    /// Seed what makes the instrument's oscillators their own by a number, such as the instrument's: each one's spread
    /// and where its wanderings stand, each a draw of its own, so that no two oscillators wander together.
    pub(crate) fn seed(&mut self, number: u64) {
        let seed = f64::from_bits(number.wrapping_mul(GOLDEN_GAMMA) | 1);
        for place in 0..OSCILLATOR_COUNT {
            self.spread[place] = 2.0 * crate::synth::oscillators::free_phase(seed, place) - 1.0;
            // Each wandering's phase a draw past the spreads', the first's past every spread, the second's past those.
            let (first, second) =
                (place + OSCILLATOR_COUNT, place + OSCILLATOR_COUNT + OSCILLATOR_COUNT);
            self.wander_phases[place] = [
                crate::synth::oscillators::free_phase(seed, first),
                crate::synth::oscillators::free_phase(seed, second),
            ];
        }
    }

    /// How far an oscillator wanders from its tuning at a moment, in cents: Drift's spread, its two slow wanderings on
    /// the instrument's own clock, so that they run on across notes, and its fast jitter; Cold Start's settling and Worn's
    /// mistuning and slip.
    fn wander(&self, place: usize, note: SampledNote, state: &OscillatorState) -> f64 {
        let (pitch, began, jitter) = (note.pitch, state.began, state.jitter[place]);
        let clock = began + note.seconds;
        let slow = |which: usize| {
            let rate = DRIFT_RATES[which] * (1.0 + DRIFT_RATE_SPREAD[which] * place as f64);
            (TAU * (rate * clock + self.wander_phases[place][which])).sin()
        };
        let wandering =
            MOST_DRIFT_CENTS * (SLOWER_WANDERING * slow(0) + FASTER_WANDERING * slow(1));
        let spread = MOST_SPREAD_CENTS * self.spread[place];
        let mut cents = self.drift * (wandering + spread + MOST_JITTER_CENTS * jitter);
        match self.character {
            Character::Warm => {}
            Character::ColdStart => {
                cents += COLD_CENTS * (-began / COLD_SETTLING_SECONDS).exp() * slow(0);
            }
            Character::Worn => {
                cents += WORN_CENTS[place];
                if pitch > WORN_SLIP_FROM {
                    cents -= (pitch - WORN_SLIP_FROM) * WORN_SLIP_CENTS;
                }
            }
        }
        cents
    }

    /// One sample of the three oscillators through the mixer: the note at a pitch, seconds into it, moved as given, its
    /// voice's drift read from when the note began and the voice's own random number, both kept in its state. Each
    /// oscillator's value is kept in the state's sides, from -1 to 1, for the Mod Matrix's Osc 1 to Osc 3 sources.
    #[inline]
    pub(crate) fn sample(&self, state: &mut OscillatorState, note: SampledNote) -> f64 {
        let SampledNote { pitch, moves, rate, .. } = note;
        // The jitter: white noise low-passed near JITTER_HERTZ, scaled so that its spread is one; a uniform draw's
        // spread is 1/sqrt(3), and a one-pole of coefficient p keeps sqrt(p/2) of it.
        let pull = (TAU * JITTER_HERTZ / rate).min(1.0);
        let jitter_scale = UNIFORM_VARIANCE_DIVISOR.sqrt() / (pull / TWICE).sqrt();
        if self.drift > 0.0 {
            for jitter in state.jitter.iter_mut() {
                *jitter += pull * (jitter_scale * white(&mut state.jitter_noise) - *jitter);
            }
        }
        let mut mix = 0.0;
        // Every oscillator runs, sounding or not, so that each can be read by the Mod Matrix.
        for (place, oscillator) in self.oscillators.iter().enumerate() {
            let wandered = self.wander(place, note, state);
            let tune = if self.snap { snapped(oscillator.cents) } else { oscillator.cents };
            let tuned = pitch
                + oscillator.range
                + (tune + wandered) / CENTS_A_SEMITONE
                + moves.pitch
                + moves.osc_pitch[place];
            let frequency = if let Some(hertz) = oscillator.hertz {
                // At an LFO's Speed it runs at its own rate whatever the note; heard, it keeps to hearing's bottom.
                if oscillator.on {
                    hertz.max(frequency_of(crate::synth::oscillators::LOWEST_PITCH))
                } else {
                    hertz.max(SLOWEST_UNHEARD_HERTZ)
                }
            } else if oscillator.on {
                frequency_of(tuned)
            } else {
                // Not heard, it may run below hearing, as an LFO; it keeps under half the rate.
                crate::synth::oscillators::unclamped_frequency_of(tuned).max(SLOWEST_UNHEARD_HERTZ)
            };
            let step = (frequency / rate).min(MOST_STEP);
            let at = state.phases[place];
            let width = moves.width + moves.osc_width[place];
            let value = if self.continuous {
                continuous(oscillator.shape, at, step, width)
            } else {
                classic(oscillator.wave, at, step, width)
            };
            state.phases[place] = (at + step).fract();
            state.sides[place] = value;
            if !oscillator.on {
                continue;
            }
            // The Mod Matrix moves the oscillator's level in the mixer from none to full; its sub keeps its own level.
            let level = (oscillator.mix + moves.osc_mix[place]).clamp(0.0, 1.0);
            mix += value * level * MIX_GAIN;
            if oscillator.sub > 0 {
                // The sub runs at a half or a quarter of its oscillator's step, so that it keeps under it, in step.
                let sub_step = step / f64::from(1 << oscillator.sub);
                let sub_at = state.sub_phases[place];
                mix += pulse(sub_at, sub_step, HALF) * oscillator.sub_level * MIX_GAIN;
                state.sub_phases[place] = (sub_at + sub_step).fract();
            }
        }
        if self.noise > 0.0 {
            mix += white(&mut state.noise_state) * self.noise * NOISE_GAIN;
        }
        // The ring modulator hears Osc 1 and Osc 2 whether or not they sound in the mix themselves.
        mix += state.sides[0] * state.sides[1] * self.ring * MIX_GAIN;
        // The mixer overloads softly as it is turned up; Feedback loops the last output back into it, as the classic
        // patch of the output into the external input does.
        let fed = mix + self.feedback * MOST_FEEDBACK * state.last_out;
        let out = (fed * MIXER_PUSH).tanh() / MIXER_PUSH;
        state.last_out = out;
        out
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_core::editing::edited::SavedObject;

    use super::*;
    use crate::constants::spec;
    use crate::dsp::testing::{HALF_SECOND, RATE, SECOND, TENTH_SECOND};
    use crate::synth::oscillators::OscillatorState;
    use crate::FULL_PERCENT;

    const OSC3: usize = 2;
    /// Each oscillator's keys of its settings the tests set, Osc 1 to Osc 3.
    const ONS: [&str; OSCILLATOR_COUNT] = [spec::OSC1_ON, spec::OSC2_ON, spec::OSC3_ON];
    const RANGES: [&str; OSCILLATOR_COUNT] = [spec::OSC1_RANGE, spec::OSC2_RANGE, spec::OSC3_RANGE];
    const WAVES: [&str; OSCILLATOR_COUNT] = [spec::OSC1_WAVE, spec::OSC2_WAVE, spec::OSC3_WAVE];
    const MIXES: [&str; OSCILLATOR_COUNT] = [spec::OSC1_MIX, spec::OSC2_MIX, spec::OSC3_MIX];
    const SUBS: [&str; OSCILLATOR_COUNT] = [spec::OSC1_SUB, spec::OSC2_SUB, spec::OSC3_SUB];

    /// Asheville compiled from its settings as the part's data holds them.
    fn panel(settings: &[(&str, Data)]) -> Asheville {
        let data =
            Data::Map(settings.iter().map(|(key, value)| ((*key).into(), value.clone())).collect());
        compiled(&AshevilleOscillators::from_data(&data))
    }

    /// The loudest sample the oscillators make in a tenth of a second of middle C.
    fn loudest(asheville: &Asheville, state: &mut OscillatorState) -> f64 {
        (0..TENTH_SECOND)
            .map(|place| {
                let note = SampledNote::unmoved(crate::dsp::MIDDLE_C).at(place as f64 / RATE);
                asheville.sample(state, note).abs()
            })
            .fold(0.0, f64::max)
    }

    /// Every oscillator switched off, each at a footage.
    fn all_off(footage: i64) -> Vec<(&'static str, Data)> {
        ONS.iter()
            .zip(RANGES)
            .flat_map(|(on, range)| [(*on, false.into()), (range, footage.into())])
            .collect()
    }

    /// An oscillator switched off is silent in the mix but still runs, so the Mod Matrix can read it; noise alone sounds.
    #[test]
    fn an_oscillator_off_still_runs_for_the_matrix_and_noise_sounds() {
        let four_octaves_down = LOW_RANGE;
        let asheville = panel(&all_off(four_octaves_down));
        let mut state = OscillatorState::default();
        let mut sides = Vec::new();
        for place in 0..SECOND {
            let note = SampledNote::unmoved(crate::dsp::MIDDLE_C).at(place as f64 / RATE);
            let out = asheville.sample(&mut state, note);
            assert_eq!(out, 0.0, "nothing heard");
            sides.push(state.sides[OSC3]);
        }
        let (lowest, highest) = sides
            .iter()
            .fold((f64::MAX, f64::MIN), |(low, high), side| (low.min(*side), high.max(*side)));
        assert!(highest - lowest > 1.0, "Osc 3 swings for the matrix");
        let mut noisy = all_off(four_octaves_down);
        noisy.push((spec::NOISE_LEVEL, Data::whole(FULL_PERCENT)));
        let most = loudest(&panel(&noisy), &mut state);
        let heard = 0.1;
        assert!(most > heard, "{most}");
    }

    /// Ring alone, Osc 1 times Osc 2 with both out of the mix, still sounds; Snap pulls a Tune near a fifth onto it and
    /// leaves one far from every interval alone.
    #[test]
    fn ring_sounds_alone_and_snap_pulls_toward_fifths() {
        let mut ringing = all_off(LOW_RANGE);
        ringing.push((spec::RING, Data::whole(FULL_PERCENT)));
        let mut state = OscillatorState::default();
        let most = loudest(&panel(&ringing), &mut state);
        let heard = 0.05;
        assert!(most > heard, "{most}");
        let (near_fifth, fifth, far) = (690.0, 700.0, 350.0);
        let pulled_within = 3.0;
        assert!((snapped(near_fifth) - fifth).abs() < pulled_within);
        assert!((snapped(-near_fifth) + fifth).abs() < pulled_within);
        assert_eq!(snapped(far), far);
    }

    /// An oscillator at an LFO's Speed runs at its own rate whatever the note: two notes an octave apart swing it alike.
    #[test]
    fn an_oscillator_at_an_lfo_speed_ignores_the_note() {
        let swings = |pitch: f64| {
            let lfo_rate = 50;
            let mut lfo = all_off(LOW_RANGE);
            lfo.push((spec::OSC3_SPEED, spec::MEDIUM.into()));
            lfo.push((spec::OSC3_RATE, lfo_rate.into()));
            let asheville = panel(&lfo);
            let mut state = OscillatorState::default();
            (0..HALF_SECOND)
                .map(|place| {
                    asheville
                        .sample(&mut state, SampledNote::unmoved(pitch).at(place as f64 / RATE));
                    state.sides[OSC3]
                })
                .collect::<Vec<_>>()
        };
        let (low, high) = (48.0, 60.0);
        assert_eq!(swings(low), swings(high));
    }

    /// A sub is its oscillator divided down: as a note starts, a sub one or two octaves under stands where its oscillator's
    /// phase puts it, so that it switches only where its oscillator's cycle begins.
    #[test]
    fn a_sub_starts_locked_to_its_oscillator() {
        let subs = [1, 2, 0];
        let mut settings: Vec<(&str, Data)> = Vec::new();
        for place in 0..OSCILLATOR_COUNT {
            settings.push((WAVES[place], spec::SAW.into()));
            settings.push((MIXES[place], Data::whole(FULL_PERCENT)));
            settings.push((SUBS[place], Data::whole(subs[place])));
        }
        let asheville = panel(&settings);
        let mut state = OscillatorState::default();
        let random = 0.3;
        asheville.begin(&mut state, random);
        let (first, second): (usize, usize) = (0, 1);
        for place in [first, second] {
            let octaves_down = asheville.oscillators[place].sub;
            let divided = state.sub_phases[place] * f64::from(1u32 << octaves_down);
            let tolerance = 1e-12;
            assert!((divided - state.phases[place]).abs() < tolerance, "oscillator {place}");
        }
    }
}
