// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The handheld chip's oscillator: its pulse of four duties, its wave channel, its noise from a shift register, and
//! its frequency sweep.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::word::ClosedSet;

use super::settings::PocketOscillators;
use super::{CHIP_VOICE, SWEEP_DIRECTION, SWEEP_PACE, SWEEP_STEP, WAVE_SHAPE};
use crate::dsp::{OCTAVE, SEMITONES_AN_OCTAVE};
use crate::synth::oscillators::chip::{NoiseLength, SweepDirection, DUTY, NOISE};
use crate::synth::oscillators::{
    frequency_of, read, tables, wrapped, ChipChannel, CompiledOscillators, OscillatorState,
    SampledNote, CHIP_CLOCK, HIGHEST_PITCH, LONGEST_PERIOD, LOWEST_PITCH, NOISE_STEPS_PER_CYCLE,
    PERIODS, SWEEP_TICKS, TABLE_SIZE,
};

/// The handheld chip's oscillator from its settings.
pub(crate) fn compiled(settings: &PocketOscillators, rate: f64) -> CompiledOscillators {
    let (tables, noise) = match settings.get(&CHIP_VOICE) {
        ChipChannel::Pulse => (Some(tables::duty_tables(settings.get(&DUTY).share(), rate)), None),
        ChipChannel::Wave => {
            (Some(tables::shape_tables(settings.get(&WAVE_SHAPE).word(), rate)), None)
        }
        ChipChannel::Noise => {
            let is_short = settings.get(&NOISE) == NoiseLength::Short;
            (None, Some(tables::shift_register_noise(is_short)))
        }
    };
    CompiledOscillators::Pocket {
        tables,
        noise,
        sweep_pace: settings.get(&SWEEP_PACE),
        sweep_up: settings.get(&SWEEP_DIRECTION) == SweepDirection::Up,
        sweep_step: settings.get(&SWEEP_STEP),
    }
}

impl CompiledOscillators {
    pub(crate) fn pocket_sample(
        &self,
        state: &mut OscillatorState,
        note: SampledNote,
    ) -> (f64, bool) {
        let SampledNote { seconds, moves, rate, .. } = note;
        let CompiledOscillators::Pocket { tables, noise, sweep_pace, sweep_up, sweep_step, .. } =
            self
        else {
            return (0.0, false);
        };
        let mut silent = false;
        if *sweep_pace > 0 {
            let due = (seconds * SWEEP_TICKS / *sweep_pace as f64) as i64;
            while state.ticks < due {
                let change = state.period >> sweep_step;
                let period = if *sweep_up { state.period + change } else { state.period - change };
                state.ticks += 1;
                if period > LONGEST_PERIOD {
                    silent = true;
                    break;
                }
                state.period = period.max(0);
            }
        }
        let unheld = CHIP_CLOCK / (PERIODS - state.period as f64)
            * OCTAVE.powf(moves.pitch / SEMITONES_AN_OCTAVE);
        let frequency = unheld.clamp(frequency_of(LOWEST_PITCH), frequency_of(HIGHEST_PITCH));
        if let Some(noise) = noise {
            state.phases[0] += frequency * NOISE_STEPS_PER_CYCLE / rate;
            return (noise[state.phases[0] as usize % noise.len()] as f64, silent);
        }
        let Some(tables) = tables else {
            return (0.0, silent);
        };
        let position = state.phases[0];
        state.phases[0] = wrapped(position + frequency * TABLE_SIZE as f64 / rate);
        (read(&tables[state.band], position), silent)
    }
}

#[cfg(test)]
mod tests {
    use crate::constants::spec;
    use crate::synth::oscillators::testing::{crossings, played};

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
