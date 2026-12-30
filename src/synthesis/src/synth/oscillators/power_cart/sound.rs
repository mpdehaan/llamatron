// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of PowerCart (../llamatron_designs/notes/synthesis/CHIP_TABLES.md, 6).

use std::f64::consts::TAU;

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::edited::SavedObject;

use super::settings::{CartChannel, PowerCartOscillators};
use super::{CHANNEL, CHIP_TUNING, CONSOLE_TONE, DIRECTION, FIRST_CHANNEL, PACE, STEP, VOICE};
use crate::dsp::blep::pulse;
use crate::dsp::flushed;
use crate::pictures::{DrawnSound, Picture, PictureInputs};
use crate::synth::oscillators::chip::{
    duty_share, nearest_clock, NoiseLength, SweepDirection, DUTY, NOISE,
};
use crate::synth::oscillators::pictures::{drawn_noise, drawn_pitch, steady_note, sweep_picture};
use crate::synth::oscillators::tables::{self, Tables};
use crate::synth::oscillators::{
    free_phase, frequency_of, read, CompiledOscillators, OscillatorState, SampledNote, Sweep,
    HIGHEST_PITCH, LOWEST_PITCH, MOST_STEP, TABLE_SIZE,
};

// After Mesen2 by Sour, GPL-3.0 (NesApu's channels, noise periods and mixer), as CHIP_TABLES.md records them.
const CPU_CLOCK: f64 = 1_789_773.0;
const PULSE_CLOCKS: f64 = 16.0;
const TRIANGLE_CLOCKS: f64 = 32.0;
const HALF_FRAMES_A_SECOND: f64 = 120.0;
const LONGEST_PERIOD: i64 = 2047;
const SHORTEST_PULSE_PERIOD: i64 = 8;
const SHORTEST_TRIANGLE_PERIOD: i64 = 2;
/// The noise's clocks, slowest first, and the fastest of them.
const NOISE_CLOCKS: [f64; 16] = [
    CPU_CLOCK / 4068.0,
    CPU_CLOCK / 2034.0,
    CPU_CLOCK / 1016.0,
    CPU_CLOCK / 762.0,
    CPU_CLOCK / 508.0,
    CPU_CLOCK / 380.0,
    CPU_CLOCK / 254.0,
    CPU_CLOCK / 202.0,
    CPU_CLOCK / 160.0,
    CPU_CLOCK / 128.0,
    CPU_CLOCK / 96.0,
    CPU_CLOCK / 64.0,
    CPU_CLOCK / 32.0,
    CPU_CLOCK / 16.0,
    CPU_CLOCK / 8.0,
    FASTEST_NOISE_CLOCK,
];
const FASTEST_NOISE_CLOCK: f64 = CPU_CLOCK / 4.0;
const TRIANGLE_LEVELS: [f64; 32] = [
    15.0, 14.0, 13.0, 12.0, 11.0, 10.0, 9.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0, 0.0, 0.0, 1.0,
    2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0,
];
/// The steps of the short noise's loop, which make one cycle of the note.
const NOISE_STEPS_A_CYCLE: f64 = 93.0;
const REGISTER_START: u16 = 1;
const REGISTER_TOP: u16 = 14;
const LONG_TAP: u16 = 1;
const SHORT_TAP: u16 = 6;
/// The mixer's curve for the triangle alone: `MIXER_GAIN / (TRIANGLE_WEIGHT / level + MIXER_OFFSET)`.
const MIXER_GAIN: f64 = 159.79;
const TRIANGLE_WEIGHT: f64 = 8227.0;
const MIXER_OFFSET: f64 = 100.0;
/// How loud each voice is against the triangle, as the mixer's curves make them.
const PULSE_LEVEL: f64 = 0.606;
const NOISE_LEVEL: f64 = 0.708;
/// The console's output filters.
const OUTPUT_HIGH_PASS: f64 = 90.0;
const OUTPUT_LOW_PASS: f64 = 14_000.0;

enum CompiledCartChannel {
    Pulse { width: f64 },
    Triangle { tables: Tables },
    Noise { tap: u16 },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PitchTable {
    Chip,
    Exact,
}

/// The pulse's sweep. A pace of zero holds the pitch.
struct ChipSweep {
    pace: i64,
    direction: SweepDirection,
    step: i64,
    channel: i64,
}

/// The coefficients of the console's output filters.
#[derive(Clone, Copy)]
struct OutputFilter {
    high: f64,
    low: f64,
}

pub struct PowerCart {
    voice: CompiledCartChannel,
    sweep: ChipSweep,
    tuning: PitchTable,
    output: Option<OutputFilter>,
    rate: f64,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct PowerCartState {
    /// Where every voice stands in its cycle, as a share of it, so that a Voice changed while a note sounds goes on
    /// from there.
    phase: f64,
    /// The period the note's sweep started from, and the one it has reached.
    start_period: i64,
    period: i64,
    ticks: i64,
    register: u16,
    last_in: f64,
    high: f64,
    low: f64,
}

/// PowerCart's voice from its settings.
pub(crate) fn compiled(settings: &PowerCartOscillators, rate: f64) -> CompiledOscillators {
    let voice = match settings.get(&VOICE) {
        CartChannel::Triangle => CompiledCartChannel::Triangle { tables: triangle_tables(rate) },
        CartChannel::Noise => CompiledCartChannel::Noise {
            tap: match settings.get(&NOISE) {
                NoiseLength::Short => SHORT_TAP,
                NoiseLength::Long => LONG_TAP,
            },
        },
        CartChannel::Pulse => CompiledCartChannel::Pulse { width: duty_share(settings.get(&DUTY)) },
    };
    CompiledOscillators::PowerCart(Box::new(PowerCart {
        voice,
        sweep: compiled_sweep(settings),
        tuning: if settings.get(&CHIP_TUNING) { PitchTable::Chip } else { PitchTable::Exact },
        output: settings.get(&CONSOLE_TONE).then(|| OutputFilter {
            high: (-TAU * OUTPUT_HIGH_PASS / rate).exp(),
            low: (-TAU * OUTPUT_LOW_PASS / rate).exp(),
        }),
        rate,
    }))
}

fn compiled_sweep(settings: &PowerCartOscillators) -> ChipSweep {
    ChipSweep {
        pace: settings.get(&PACE),
        direction: settings.get(&DIRECTION),
        step: settings.get(&STEP),
        channel: settings.get(&CHANNEL),
    }
}

/// The triangle's 32 steps, through the mixer's curve.
fn triangle_tables(rate: f64) -> Tables {
    let steps: Vec<f64> = TRIANGLE_LEVELS.iter().map(|level| mixed_triangle(*level)).collect();
    tables::cycle_tables(&steps, rate)
}

fn mixed_triangle(level: f64) -> f64 {
    if level == 0.0 {
        return 0.0;
    }
    MIXER_GAIN / (TRIANGLE_WEIGHT / level + MIXER_OFFSET)
}

fn pulse_period(frequency: f64) -> i64 {
    let period = (CPU_CLOCK / (PULSE_CLOCKS * frequency) - 1.0).round() as i64;
    period.clamp(SHORTEST_PULSE_PERIOD, LONGEST_PERIOD)
}

fn pulse_frequency(period: i64) -> f64 {
    CPU_CLOCK / (PULSE_CLOCKS * (period + 1) as f64)
}

fn triangle_chip_frequency(frequency: f64) -> f64 {
    let period = (CPU_CLOCK / (TRIANGLE_CLOCKS * frequency) - 1.0).round() as i64;
    let held = period.clamp(SHORTEST_TRIANGLE_PERIOD, LONGEST_PERIOD);
    CPU_CLOCK / (TRIANGLE_CLOCKS * (held + 1) as f64)
}

pub(super) fn wave_drawn(inputs: &PictureInputs<'_>) -> DrawnSound {
    match VOICE.value_in(inputs.part) {
        CartChannel::Noise => drawn_noise(inputs, NOISE_STEPS_A_CYCLE),
        CartChannel::Pulse | CartChannel::Triangle => steady_note(inputs),
    }
}

/// The picture of how the sweep moves a note's pitch: the pulse's alone, as the chip has no other.
pub(super) fn sweep_drawn(inputs: &PictureInputs<'_>) -> Picture {
    let pitch = drawn_pitch(inputs);
    let part = compiled(&PowerCartOscillators::from_data(inputs.part), inputs.rate);
    let mut state = OscillatorState::default();
    part.retune(&mut state, pitch, Sweep::Restarts);
    let state = &mut state.power_cart;
    sweep_picture(pitch, |seconds| match &part {
        CompiledOscillators::PowerCart(cart) => match cart.voice {
            CompiledCartChannel::Pulse { .. } => {
                let is_over = cart.step_sweep(state, seconds);
                (!is_over).then(|| cart.swept_frequency(state, frequency_of(pitch)))
            }
            CompiledCartChannel::Triangle { .. } => {
                Some(cart.triangle_frequency(frequency_of(pitch)))
            }
            CompiledCartChannel::Noise { .. } => Some(frequency_of(pitch)),
        },
        _ => None,
    })
}

impl PowerCart {
    pub(crate) fn free_run(&self, state: &mut OscillatorState, random: f64) {
        state.power_cart.phase = free_phase(random, 0);
    }

    /// Set the period that a struck note's sweep starts from.
    pub(crate) fn retune(&self, state: &mut OscillatorState, pitch: f64, sweep: Sweep) {
        let state = &mut state.power_cart;
        state.start_period = pulse_period(frequency_of(pitch));
        state.period = state.start_period;
        if sweep == Sweep::Restarts {
            state.ticks = 0;
        }
        if state.register == 0 {
            state.register = REGISTER_START;
        }
    }

    #[inline]
    pub(crate) fn sample(&self, state: &mut OscillatorState, note: SampledNote) -> (f64, bool) {
        let band = state.band;
        let state = &mut state.power_cart;
        let frequency = frequency_of(note.pitch + note.moves.pitch);
        let (level, is_over) = match &self.voice {
            CompiledCartChannel::Pulse { width } => {
                let is_over = self.step_sweep(state, note.seconds);
                let level = self.pulse_sample(state, frequency, *width);
                (level, is_over)
            }
            CompiledCartChannel::Triangle { tables } => {
                let played = self.triangle_frequency(frequency);
                let position = state.phase * TABLE_SIZE as f64;
                let next = state.phase + played / self.rate;
                state.phase = next - next.floor();
                (read(&tables[band], position), false)
            }
            CompiledCartChannel::Noise { tap } => {
                (self.noise_sample(state, frequency, *tap), false)
            }
        };
        (self.filtered(state, level), is_over)
    }

    /// Step the sweep to a time into the note, and return whether the chip has silenced it.
    #[inline]
    fn step_sweep(&self, state: &mut PowerCartState, seconds: f64) -> bool {
        let sweep = &self.sweep;
        if sweep.pace == 0 {
            return false;
        }
        let due = (seconds * HALF_FRAMES_A_SECOND / sweep.pace as f64) as i64;
        while state.ticks < due {
            state.ticks += 1;
            let target = sweep.target(state.period);
            if !(SHORTEST_PULSE_PERIOD..=LONGEST_PERIOD).contains(&target) {
                return true;
            }
            state.period = target;
        }
        false
    }

    #[inline]
    fn pulse_sample(&self, state: &mut PowerCartState, frequency: f64, width: f64) -> f64 {
        let step = (self.swept_frequency(state, frequency) / self.rate).min(MOST_STEP);
        let phase = state.phase;
        let next = phase + step;
        state.phase = next - next.floor();
        pulse(phase, step, width) * PULSE_LEVEL
    }

    /// The frequency that the pulse plays for a note's, moved as far as the sweep has gone.
    #[inline]
    fn swept_frequency(&self, state: &PowerCartState, frequency: f64) -> f64 {
        let swept = (state.start_period + 1) as f64 / (state.period + 1) as f64;
        let wanted = frequency * swept;
        match self.tuning {
            PitchTable::Chip => pulse_frequency(pulse_period(wanted)),
            PitchTable::Exact => {
                wanted.clamp(frequency_of(LOWEST_PITCH), frequency_of(HIGHEST_PITCH))
            }
        }
    }

    /// The frequency that the triangle plays for a note's.
    #[inline]
    fn triangle_frequency(&self, frequency: f64) -> f64 {
        match self.tuning {
            PitchTable::Chip => triangle_chip_frequency(frequency),
            PitchTable::Exact => frequency,
        }
    }

    /// The average of what the register holds through a sample.
    #[inline]
    fn noise_sample(&self, state: &mut PowerCartState, frequency: f64, tap: u16) -> f64 {
        let wanted = frequency * NOISE_STEPS_A_CYCLE;
        let clock = match self.tuning {
            PitchTable::Chip => nearest_clock(&NOISE_CLOCKS, wanted),
            PitchTable::Exact => wanted.min(FASTEST_NOISE_CLOCK),
        };
        let mut left = clock / self.rate;
        let whole = left;
        let mut sum = 0.0;
        while left > 0.0 {
            let held = left.min((1.0 - state.phase).max(0.0));
            sum += register_level(state.register) * held;
            state.phase += held;
            left -= held;
            if state.phase >= 1.0 {
                state.phase = 0.0;
                state.register = stepped_register(state.register, tap);
            }
        }
        sum / whole * NOISE_LEVEL
    }

    #[inline]
    fn filtered(&self, state: &mut PowerCartState, level: f64) -> f64 {
        let Some(output) = self.output else {
            return level;
        };
        let passed = output.high * (state.high + level - state.last_in);
        state.last_in = level;
        state.high = flushed(passed);
        state.low = flushed(passed + (state.low - passed) * output.low);
        state.low
    }
}

impl ChipSweep {
    /// The period after one step. The two channels subtract differently.
    #[inline]
    fn target(&self, period: i64) -> i64 {
        let change = period >> self.step;
        match (self.direction, self.channel) {
            (SweepDirection::Down, _) => period + change,
            (SweepDirection::Up, FIRST_CHANNEL) => period - change - 1,
            (SweepDirection::Up, _) => period - change,
        }
    }
}

#[inline]
fn register_level(register: u16) -> f64 {
    if register & 1 == 1 {
        -1.0
    } else {
        1.0
    }
}

#[inline]
fn stepped_register(register: u16, tap: u16) -> u16 {
    let feedback = (register ^ (register >> tap)) & 1;
    (register >> 1) | (feedback << REGISTER_TOP)
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use super::*;
    use crate::constants::{file_format, spec};
    use crate::dsp::testing::{RATE, SECOND};
    use crate::synth::oscillators;

    fn played(pairs: &[(&str, Data)], pitch: f64) -> Vec<f32> {
        let mut spec = vec![(Data::from(spec::TYPE), spec::POWER_CART.into())];
        for (key, value) in pairs {
            spec.push(((*key).into(), value.clone()));
        }
        let part = oscillators::compiled(&Data::Map(spec), RATE);
        let mut state = OscillatorState::default();
        part.begin(&mut state, pitch, None);
        let no_reach = 0.0;
        part.choose_band(&mut state, pitch, no_reach);
        (0..SECOND)
            .map(|place| {
                let note =
                    SampledNote { seconds: place as f64 / RATE, ..SampledNote::unmoved(pitch) };
                part.sample(&mut state, note).left as f32
            })
            .collect()
    }

    fn rises(samples: &[f32]) -> usize {
        let pairs = samples.iter().zip(&samples[1..]);
        pairs.filter(|(last, next)| **last < 0.0 && **next >= 0.0).count()
    }

    #[test]
    fn the_pulse_and_the_triangle_play_their_notes() {
        let (pitch, hertz, stray) = (57.0, 220, 2);
        for voice in [spec::PULSE, spec::TRIANGLE] {
            let samples = played(&[(spec::CHIP_VOICE, voice.into())], pitch);
            let counted = rises(&samples);
            assert!(counted.abs_diff(hertz) <= stray, "{voice}: {counted}");
        }
    }

    #[test]
    fn the_short_noise_repeats_every_93_steps_and_the_long_one_does_not() {
        let cycle = NOISE_STEPS_A_CYCLE as usize;
        let run = |tap: u16| {
            let mut register = REGISTER_START;
            for _ in 0..cycle {
                register = stepped_register(register, tap);
            }
            register
        };
        assert_eq!(run(SHORT_TAP), REGISTER_START);
        assert_ne!(run(LONG_TAP), REGISTER_START);
    }

    #[test]
    fn a_sweep_moves_the_pitch_the_way_it_goes_and_off_the_bottom_ends_the_note() {
        let pitch = 57.0;
        let (up, down) = (file_format::ChipDirection::UP, file_format::ChipDirection::DOWN);
        let (slowest, step) = (8, 5);
        let swept = |direction: &str| {
            let pairs = [
                (spec::SWEEP_PACE, Data::whole(slowest)),
                (spec::SWEEP_STEP, Data::whole(step)),
                (spec::SWEEP_DIRECTION, direction.into()),
            ];
            rises(&played(&pairs, pitch))
        };
        let held = rises(&played(&[], pitch));
        assert!(swept(up) > held && swept(down) < held);
    }

    #[test]
    fn the_two_channels_sweep_up_to_different_periods() {
        let (period, step) = (400, 3);
        let sweep =
            |channel: i64| ChipSweep { pace: 1, direction: SweepDirection::Up, step, channel };
        let second = FIRST_CHANNEL + 1;
        assert_eq!(sweep(FIRST_CHANNEL).target(period) + 1, sweep(second).target(period));
    }
}
