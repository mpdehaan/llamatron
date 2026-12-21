// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of Glitch Computer. Patterns are averaged over each sample at four times the rate, so that their
//! jumps are band-limited at any pitch.

use std::sync::{Arc, OnceLock};

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::word::ClosedSet;
use rustfft::num_complex::Complex;
use rustfft::FftPlanner;

use super::settings::GlitchComputerOscillators;
use super::tones::{patterns, LevelCycle, DRIVER_COUNT, TONE_COUNT};
use super::{DRIVEN_BY, TONE};
use crate::dsp::oversample::Halfband;
use crate::dsp::{signed_draw, GOLDEN_GAMMA};
use crate::synth::oscillators::grain::{self, moved_choice, GrainState, GRAIN};
use crate::synth::oscillators::{
    frequency_of, type_move, CompiledOscillators, OscillatorModulation, OscillatorState, MOST_STEP,
};

const OVERSAMPLING: usize = 4;
/// The level that every tone is brought to.
const TONE_LEVEL: f64 = 0.45;
/// How loud a tone may be turned up or down to match the others.
const LOUDEST_GAIN: f64 = 1.6;
/// How long the fade from one tone to the next lasts, in seconds.
const FADE_SECONDS: f64 = 0.001;
/// The note that loudness is compared at, in hertz.
const COMPARED_AT: f64 = 130.0;
/// The A-weighting curve's poles in hertz (IEC 61672), and the gain that makes it 1 at 1 kHz.
const A_LOWEST_POLE: f64 = 20.6;
const A_LOW_POLE: f64 = 107.7;
const A_HIGH_POLE: f64 = 737.9;
const A_HIGHEST_POLE: f64 = 12194.0;
const A_AT_ONE_KILOHERTZ: f64 = 1.2589;
/// The level a tone's weighted power is brought to, half of full scale.
const WEIGHTED_LEVEL: f64 = 0.5;
/// The most cycles of its pattern a tone starts into, drawn by the note.
const MOST_START_CYCLES: f64 = 64.0;

/// A pattern without its offset, as the sum of the levels before each step.
struct SummedPattern {
    sums: Vec<f64>,
    levels: Vec<f64>,
    steps_in_cycle: f64,
    gain: f64,
}

impl SummedPattern {
    fn new(pattern: &LevelCycle) -> SummedPattern {
        let count = pattern.levels.len() as f64;
        let mean = pattern.levels.iter().sum::<f64>() / count;
        let levels: Vec<f64> = pattern.levels.iter().map(|level| level - mean).collect();
        let mut sums = Vec::with_capacity(levels.len());
        let mut sum = 0.0;
        for level in &levels {
            sums.push(sum);
            sum += level;
        }
        let steps_in_cycle = pattern.steps_in_cycle as f64;
        SummedPattern {
            gain: matching_gain(&levels, steps_in_cycle) * TONE_LEVEL,
            sums,
            levels,
            steps_in_cycle,
        }
    }

    #[inline]
    fn sum_at(&self, step: f64) -> f64 {
        let count = self.levels.len() as f64;
        let place = step - (step / count).floor() * count;
        let index = (place as usize).min(self.levels.len() - 1);
        self.sums[index] + self.levels[index] * (place - index as f64)
    }

    /// The average level from one place to another, in cycles.
    #[inline]
    fn average(&self, from: f64, to: f64) -> f64 {
        let (first, last) = (from * self.steps_in_cycle, to * self.steps_in_cycle);
        (self.sum_at(last) - self.sum_at(first)) / (last - first) * self.gain
    }
}

/// The gain that brings a tone to the loudness of the others, by its A-weighted level.
fn matching_gain(levels: &[f64], steps_in_cycle: f64) -> f64 {
    let mut bins: Vec<Complex<f64>> =
        levels.iter().map(|level| Complex::new(*level, 0.0)).collect();
    FftPlanner::new().plan_fft_forward(bins.len()).process(&mut bins);
    let count = bins.len() as f64;
    let mut power = 0.0;
    for (index, bin) in bins.iter().enumerate().take(bins.len() / 2 + 1).skip(1) {
        let share = index as f64 / count;
        let held = (std::f64::consts::PI * share).sin() / (std::f64::consts::PI * share);
        let weight = a_weight(share * steps_in_cycle * COMPARED_AT) * held;
        power += 2.0 * bin.norm_sqr() / (count * count) * weight * weight;
    }
    (WEIGHTED_LEVEL / power.sqrt()).clamp(1.0 / LOUDEST_GAIN, LOUDEST_GAIN)
}

// The A-weighting curve of IEC 61672, as a factor of amplitude that is 1 at 1 kHz.
fn a_weight(hertz: f64) -> f64 {
    let squared = hertz * hertz;
    let top = A_HIGHEST_POLE * A_HIGHEST_POLE * squared * squared;
    let low = squared + A_LOWEST_POLE * A_LOWEST_POLE;
    let middle =
        ((squared + A_LOW_POLE * A_LOW_POLE) * (squared + A_HIGH_POLE * A_HIGH_POLE)).sqrt();
    let high = squared + A_HIGHEST_POLE * A_HIGHEST_POLE;
    A_AT_ONE_KILOHERTZ * top / (low * middle * high)
}

/// Every tone alone and by every driver, worked out once and shared by every instrument. A tone's row holds it alone
/// and then by each driver.
struct ToneBank {
    rows: Vec<Vec<SummedPattern>>,
}

static BANK: OnceLock<Arc<ToneBank>> = OnceLock::new();

impl ToneBank {
    fn shared() -> Arc<ToneBank> {
        Arc::clone(BANK.get_or_init(|| Arc::new(ToneBank::build())))
    }

    fn build() -> ToneBank {
        let patterns = patterns();
        let rows = patterns.iter().map(|tone| row_of(tone, &patterns)).collect();
        ToneBank { rows }
    }
}

fn row_of(tone: &LevelCycle, drivers: &[LevelCycle]) -> Vec<SummedPattern> {
    let mut row = vec![SummedPattern::new(tone)];
    for driver in drivers {
        row.push(SummedPattern::new(&tone.driven_by(driver)));
    }
    row
}

/// Which tone sounds, and the index of its driver among the choices, where 0 is none.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct ToneChoice {
    tone: usize,
    driver: usize,
}

pub struct GlitchComputer {
    bank: Arc<ToneBank>,
    choice: ToneChoice,
    grain: usize,
    rate: f64,
    seed: u64,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct GlitchComputerState {
    /// How many cycles the note has lasted, from a start that the instrument and the note decide.
    cycles: f64,
    choice: ToneChoice,
    last_choice: ToneChoice,
    /// How much of the last choice is still heard.
    fade: f64,
    first_down: Halfband,
    second_down: Halfband,
    grain: GrainState,
}

/// Glitch Computer from its settings, its tone and its driver each by its place among them.
pub(crate) fn compiled(settings: &GlitchComputerOscillators, rate: f64) -> CompiledOscillators {
    CompiledOscillators::GlitchComputer(Box::new(GlitchComputer {
        bank: ToneBank::shared(),
        choice: ToneChoice {
            tone: settings.get(&TONE).index(),
            driver: settings.get(&DRIVEN_BY).index(),
        },
        grain: grain::choice_of(settings.get(&GRAIN)),
        rate,
        seed: 1,
    }))
}

impl GlitchComputer {
    pub(crate) fn seed(&mut self, seed: u64) {
        self.seed = seed;
    }

    pub(crate) fn begin(&self, state: &mut OscillatorState, pitch: f64) {
        let mut seed = pitch.to_bits() ^ self.seed.wrapping_mul(GOLDEN_GAMMA);
        let start = (signed_draw(&mut seed, GOLDEN_GAMMA).abs() * MOST_START_CYCLES).floor();
        state.glitch_computer.cycles = start;
        state.glitch_computer.choice = self.choice;
    }

    pub(crate) fn free_run(&self, state: &mut OscillatorState, start_phase: f64) {
        state.glitch_computer.cycles += start_phase;
    }

    #[inline]
    pub(crate) fn sample(
        &self,
        state: &mut OscillatorState,
        pitch: f64,
        moves: OscillatorModulation,
    ) -> f64 {
        let state = &mut state.glitch_computer;
        let step = (frequency_of(pitch + moves.pitch) / self.rate).min(MOST_STEP);
        let from = state.cycles;
        state.cycles += step;
        let wanted = self.moved_choice(&moves);
        if wanted != state.choice && state.cycles.floor() > from.floor() {
            state.last_choice = state.choice;
            state.choice = wanted;
            state.fade = 1.0;
        }
        let out = self.averaged(state, from, step);
        if state.fade > 0.0 {
            state.fade -= 1.0 / (FADE_SECONDS * self.rate);
        }
        let grain_share = moves.of_type[type_move::GRAIN];
        let choice = moved_choice(self.grain, grain_share, grain::CHOICE_COUNT);
        state.grain.process(out, choice, step)
    }

    fn moved_choice(&self, moves: &OscillatorModulation) -> ToneChoice {
        let tone = moves.of_type[type_move::TONE];
        let driver = moves.of_type[type_move::DRIVEN_BY];
        ToneChoice {
            tone: moved_choice(self.choice.tone, tone, TONE_COUNT),
            driver: moved_choice(self.choice.driver, driver, DRIVER_COUNT),
        }
    }

    #[inline]
    fn averaged(&self, state: &mut GlitchComputerState, from: f64, step: f64) -> f64 {
        let mut values = [0.0; OVERSAMPLING];
        let part = step / OVERSAMPLING as f64;
        for (index, value) in values.iter_mut().enumerate() {
            let start = from + part * index as f64;
            *value = self.faded(state, start, start + part);
        }
        let [first, second, third, fourth] = values;
        let earlier = state.first_down.down(first, second);
        let later = state.first_down.down(third, fourth);
        state.second_down.down(earlier, later)
    }

    #[inline]
    fn faded(&self, state: &GlitchComputerState, from: f64, to: f64) -> f64 {
        let now = self.pattern(state.choice).average(from, to);
        if state.fade <= 0.0 {
            return now;
        }
        let last = self.pattern(state.last_choice).average(from, to);
        now + (last - now) * state.fade
    }

    #[inline]
    fn pattern(&self, choice: ToneChoice) -> &SummedPattern {
        &self.bank.rows[choice.tone][choice.driver]
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use super::*;
    use crate::constants::spec;
    use crate::dsp::spectrum::stray_decibels;
    use crate::dsp::testing::{decibels, rms, RATE, SECOND};
    use crate::synth::oscillators::glitch_computer::tones::{DRIVERS, LETTERS};
    use crate::synth::oscillators::{self, SampledNote};

    /// A note of a whole number of hertz, so that its harmonics stand on whole hertz.
    const HERTZ: usize = 220;
    const PITCH: f64 = 57.0;
    const HIGH_HERTZ: usize = 3520;
    const HIGH_PITCH: f64 = 105.0;

    fn played(tone: &str, driver: &str, pitch: f64) -> Vec<f32> {
        let spec = Data::Map(vec![
            (spec::TYPE.into(), spec::GLITCH_COMPUTER.into()),
            (spec::TONE.into(), tone.into()),
            (spec::DRIVEN_BY.into(), driver.into()),
        ]);
        let part = oscillators::compiled(&spec, RATE);
        let mut state = OscillatorState::default();
        part.begin(&mut state, pitch, None);
        part.free_run(&mut state, 0.0, 0.0);
        (0..SECOND + SECOND)
            .map(|_| part.sample(&mut state, SampledNote::unmoved(pitch)).left as f32)
            .collect()
    }

    #[test]
    fn the_square_is_clean_on_a_low_note_and_a_high_one() {
        let (low_limit, high_limit) = (-50.0, -40.0);
        let low = stray_decibels(&played(spec::TONE_A, spec::OFF, PITCH), SECOND, HERTZ);
        assert!(low < low_limit, "{low:.1} dB");
        let high = played(spec::TONE_A, spec::OFF, HIGH_PITCH);
        let high = stray_decibels(&high, SECOND, HIGH_HERTZ);
        assert!(high < high_limit, "{high:.1} dB");
    }

    #[test]
    fn every_other_tone_has_energy_between_the_notes_harmonics() {
        let least = -25.0;
        for tone in &LETTERS[1..] {
            let stray = stray_decibels(&played(tone, spec::OFF, PITCH), SECOND, HERTZ);
            assert!(stray > least, "{tone}: {stray:.1} dB");
        }
    }

    #[test]
    fn every_tone_is_near_the_same_level_and_every_playing_of_one_is_the_same() {
        let (quietest, loudest) = (-14.0, -2.0);
        for tone in LETTERS {
            let samples = played(tone, spec::OFF, PITCH);
            let level = decibels(rms(&samples));
            assert!((quietest..loudest).contains(&level), "{tone}: {level:.1} dB");
            assert!(samples == played(tone, spec::OFF, PITCH), "{tone}");
        }
    }

    /// No tone falls silent when another, or itself, drives it: the level left once the pattern's offset is taken out
    /// stays near the plain tone's.
    #[test]
    fn every_tone_sounds_whichever_tone_drives_it() {
        let quietest = -20.0;
        for tone in LETTERS {
            for driver in &DRIVERS[1..] {
                let samples = played(tone, driver, PITCH);
                let offset = samples.iter().sum::<f32>() / samples.len() as f32;
                let varying: Vec<f32> = samples.iter().map(|sample| sample - offset).collect();
                let level = decibels(rms(&varying));
                assert!(level > quietest, "{tone} driven by {driver}: {level:.1} dB");
            }
        }
    }

    #[test]
    fn a_driver_changes_every_tone() {
        for tone in LETTERS {
            let plain = played(tone, spec::OFF, PITCH);
            let driven = played(tone, spec::TONE_G, PITCH);
            let difference: Vec<f32> = plain.iter().zip(&driven).map(|(a, b)| a - b).collect();
            let least_change = 0.1;
            assert!(rms(&difference) > least_change * rms(&plain), "{tone}");
        }
    }
}
