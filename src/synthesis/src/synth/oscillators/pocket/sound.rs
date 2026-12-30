// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The handheld chip's oscillator: its pulse of four duties, its wave channel, its noise from a shift register, and
//! its frequency sweep.

use std::sync::Arc;

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::word::ClosedSet;

use super::settings::PocketOscillators;
use super::{noise, CHIP_VOICE, SWEEP_DIRECTION, SWEEP_PACE, SWEEP_STEP, WAVE_SHAPE};
use crate::dsp::steps::StepKernel;
use crate::dsp::{OCTAVE, SEMITONES_AN_OCTAVE};
use crate::pictures::{DrawnSound, Picture, PictureInputs};
use crate::synth::oscillators::chip::{duty_share, nearest_clock, SweepDirection, DUTY, NOISE};
use crate::synth::oscillators::phases::{Paces, PhaseEdge, Phases};
use crate::synth::oscillators::pictures::{drawn_noise, drawn_pitch, steady_note, sweep_picture};
use crate::synth::oscillators::wave_tables::WaveTables;
use crate::synth::oscillators::{
    frequency_of, tables, wrapped, ChipChannel, CompiledOscillators, OscillatorState, SampledNote,
    Sweep, HIGHEST_PITCH, LONGEST_PERIOD, LOWEST_PITCH, NOISE_STEPS_PER_CYCLE, PERIODS,
    SWEEP_TICKS, TABLE_SIZE,
};

/// How often the pulse's cycle and the wave's repeat at the shortest period, in hertz: for one period the wave, of twice
/// the steps, plays an octave under the pulse.
const PULSE_CLOCK: f64 = 131_072.0;
const WAVE_CLOCK: f64 = 65_536.0;

/// What a voice of the chip plays: a cycle, or its register's noise, by the bits it feeds back into and its clocks,
/// slowest first.
pub enum PocketVoice {
    Cycle(Arc<WaveTables>),
    Noise { feedback: u16, clocks: Vec<f64>, steps: &'static StepKernel },
}

/// The handheld chip's oscillator from its settings.
pub(crate) fn compiled(settings: &PocketOscillators, rate: f64) -> CompiledOscillators {
    let channel = settings.get(&CHIP_VOICE);
    let cycle = |cycle: Vec<f64>| PocketVoice::Cycle(WaveTables::shared(cycle, rate));
    let voice = match channel {
        ChipChannel::Pulse => cycle(tables::duty_cycle(duty_share(settings.get(&DUTY)))),
        ChipChannel::Wave => cycle(tables::drawn_cycle(settings.get(&WAVE_SHAPE).word())),
        ChipChannel::Noise => PocketVoice::Noise {
            feedback: noise::feedback(settings.get(&NOISE)),
            clocks: noise::clocks(),
            steps: StepKernel::shared(),
        },
    };
    CompiledOscillators::Pocket {
        voice,
        clock: match channel {
            ChipChannel::Pulse | ChipChannel::Noise => PULSE_CLOCK,
            ChipChannel::Wave => WAVE_CLOCK,
        },
        sweep: PocketSweep {
            pace: settings.get(&SWEEP_PACE),
            up: settings.get(&SWEEP_DIRECTION) == SweepDirection::Up,
            step: settings.get(&SWEEP_STEP),
        },
    }
}

/// The chip's sweep: how many ticks of its clock pass from one step to the next, none for a sweep that is off; which
/// way it goes; and how many halvings of the register's value each step moves it by.
#[derive(Clone, Copy)]
pub struct PocketSweep {
    pace: i64,
    up: bool,
    step: i64,
}

impl PocketSweep {
    /// Step a note's register through the sweeps due by some seconds into the note; whether the chip has silenced it.
    #[inline]
    fn move_register(self, state: &mut OscillatorState, seconds: f64) -> bool {
        // The clock ticks with the sweep off too, so that a sweep switched on, or its pace changed, goes on from here.
        let now = (seconds * SWEEP_TICKS) as i64;
        let ticked = state.ticks.replace(now).unwrap_or(now);
        for _ in sweeps_due(ticked, now, self.pace) {
            let change = state.period >> self.step;
            let period = if self.up { state.period + change } else { state.period - change };
            if period > LONGEST_PERIOD {
                return true;
            }
            state.period = period.max(0);
        }
        false
    }
}

/// The frequency that a register plays on a clock, in hertz.
#[inline]
pub(crate) fn hertz_of(clock: f64, period: i64) -> f64 {
    clock / (PERIODS - period as f64)
}

/// The register that plays a pitch on a clock.
pub(crate) fn register_of(clock: f64, pitch: f64) -> i64 {
    nearest_register(PERIODS - clock / frequency_of(pitch))
}

/// The nearest value the register can take.
fn nearest_register(period: f64) -> i64 {
    (period.round() as i64).clamp(0, LONGEST_PERIOD)
}

pub(super) fn wave_drawn(inputs: &PictureInputs<'_>) -> DrawnSound {
    match CHIP_VOICE.value_in(inputs.part) {
        ChipChannel::Noise => drawn_noise(inputs, NOISE_STEPS_PER_CYCLE),
        ChipChannel::Pulse | ChipChannel::Wave => steady_note(inputs),
    }
}

/// The picture of how the sweep moves a note's pitch.
pub(super) fn sweep_drawn(inputs: &PictureInputs<'_>) -> Picture {
    let pitch = drawn_pitch(inputs);
    let part = compiled(&PocketOscillators::from_data(inputs.part), inputs.rate);
    let mut state = OscillatorState::default();
    part.retune(&mut state, pitch, Sweep::Restarts);
    sweep_picture(pitch, |seconds| match &part {
        CompiledOscillators::Pocket { clock, sweep, .. } => {
            let silent = sweep.move_register(&mut state, seconds);
            (!silent).then(|| hertz_of(*clock, state.period))
        }
        _ => None,
    })
}

impl CompiledOscillators {
    /// Move the register of a note sounding on the clock of the Pocket an edit replaces to this one's, by how far each
    /// clock's register for the note's pitch stands from its end: a note no sweep has moved then stands where a new one
    /// would, and a swept one as far from its pitch as it was.
    pub(crate) fn carry_register(
        &self,
        state: &mut OscillatorState,
        from: &CompiledOscillators,
        pitch: f64,
    ) {
        let (
            CompiledOscillators::Pocket { clock, .. },
            CompiledOscillators::Pocket { clock: old_clock, .. },
        ) = (self, from)
        else {
            return;
        };
        let to_end = |period: i64| PERIODS - period as f64;
        let ratio = to_end(register_of(*clock, pitch)) / to_end(register_of(*old_clock, pitch));
        state.period = nearest_register(PERIODS - to_end(state.period) * ratio);
    }

    pub(crate) fn pocket_sample(
        &self,
        state: &mut OscillatorState,
        note: SampledNote,
    ) -> (f64, bool) {
        let SampledNote { seconds, moves, rate, .. } = note;
        let CompiledOscillators::Pocket { voice, clock, sweep } = self else {
            return (0.0, false);
        };
        let silent = sweep.move_register(state, seconds);
        let unheld =
            hertz_of(*clock, state.period) * OCTAVE.powf(moves.pitch / SEMITONES_AN_OCTAVE);
        let frequency = unheld.clamp(frequency_of(LOWEST_PITCH), frequency_of(HIGHEST_PITCH));
        let level = match voice {
            PocketVoice::Cycle(tables) => {
                let position = state.phases[0];
                state.phases[0] = wrapped(position + frequency * TABLE_SIZE as f64 / rate);
                tables.read(state.band, position)
            }
            PocketVoice::Noise { feedback, clocks, steps } => {
                if state.speeds_for != frequency {
                    state.speeds[0] = nearest_clock(clocks, frequency * NOISE_STEPS_PER_CYCLE);
                    state.speeds_for = frequency;
                }
                noise_sample(state, state.speeds[0] / rate, *feedback, steps)
            }
        };
        (level, silent)
    }
}

/// The sweeps due from one tick of the clock to another, one each time the pace's ticks have gone by.
#[inline]
fn sweeps_due(from: i64, to: i64, pace: i64) -> std::ops::Range<i64> {
    if pace == 0 || from == to {
        return 0..0;
    }
    from / pace..to / pace
}

/// One sample of the noise, its register shifted some times a sample, each change of its level a band-limited step.
#[inline]
fn noise_sample(
    state: &mut OscillatorState,
    shifts_a_sample: f64,
    feedback: u16,
    steps: &StepKernel,
) -> f64 {
    let paces = Paces { own: shifts_a_sample, second: 0.0, synced_to: None };
    let mut phases = Phases { own: state.phases[0], ..Phases::default() };
    let mut left = 1.0;
    loop {
        state.stepped.jump_to(steps, state.chip_register.level(), left);
        if phases.move_to_edge(paces, 1.0, &mut left) != Some(PhaseEdge::Own) {
            break;
        }
        state.chip_register.shift(feedback);
    }
    state.phases[0] = phases.own;
    state.stepped.next()
}

#[cfg(test)]
mod tests {
    use crate::constants::spec;
    use crate::synth::oscillators::testing::{crossings, played};

    /// The Pocket's wave plays an octave under the pulse's lowest note, C1 at its own pitch, where the pulse stops at
    /// 64 Hz.
    #[test]
    fn the_wave_reaches_an_octave_under_the_pulse() {
        let (c1, c1_hertz, lowest_pulse) = (24.0, 33, 64);
        for (channel, hertz) in [(spec::WAVE, c1_hertz), (spec::PULSE, lowest_pulse)] {
            let samples = played(
                vec![(spec::TYPE, spec::POCKET.into()), (spec::CHIP_VOICE, channel.into())],
                c1,
            );
            assert!(crossings(&samples).abs_diff(hertz) <= 1, "{channel}: {}", crossings(&samples));
        }
    }

    /// The noise plays only at the chip's own clocks, so that two notes a quarter step apart sound the same where one
    /// clock is nearest both.
    #[test]
    fn the_noise_plays_at_the_chips_own_clocks() {
        let (note, a_quarter_step_up) = (57.0, 57.5);
        let noise =
            || vec![(spec::TYPE, spec::POCKET.into()), (spec::CHIP_VOICE, spec::NOISE.into())];
        assert_eq!(played(noise(), note), played(noise(), a_quarter_step_up));
    }

    /// The Pocket's noise channel is noise, pitched by the note: far more crossings than its pitch.
    #[test]
    fn the_pockets_noise_crosses_far_more_often_than_its_pitch() {
        let (pitch, hertz, far_more) = (57.0, 220, 2);
        let noise = played(
            vec![(spec::TYPE, spec::POCKET.into()), (spec::CHIP_VOICE, spec::NOISE.into())],
            pitch,
        );
        assert!(crossings(&noise) > far_more * hertz, "{}", crossings(&noise));
    }
}
