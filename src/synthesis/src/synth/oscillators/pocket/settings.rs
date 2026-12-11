// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Pocket's settings as an object: its chip's Voice, the pulse's Duty, the wave channel's Shape, the noise's
//! length, the sweep's Pace, Direction and Step, and its Detune and Fine.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;
use llamatron_core::editing::word::ClosedSet;

use super::{CHIP_VOICE, DUTY, NOISE, SWEEP_DIRECTION, SWEEP_PACE, SWEEP_STEP, WAVE_SHAPE};
use crate::constants::spec;
use crate::settings::{part_data, Chosen, Whole, Written};
use crate::synth::oscillators::chip::{Duty, NoiseLength, SweepDirection};
use crate::synth::oscillators::detuning::DetuneAndFine;
use crate::synth::oscillators::{
    column, oscillators_tab, ChipChannel, CompiledOscillators, OscillatorSettings,
};

impl ClosedSet for ChipChannel {
    const ALL: &'static [ChipChannel] =
        &[ChipChannel::Pulse, ChipChannel::Wave, ChipChannel::Noise];
    const WORDS: &'static [&'static str] = &[spec::PULSE, spec::WAVE, spec::NOISE];
}

/// The shapes the wave channel's table is drawn in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaveShape {
    Triangle,
    Saw,
    Square,
    Sine,
    Organ,
}

impl ClosedSet for WaveShape {
    const ALL: &'static [WaveShape] = &[
        WaveShape::Triangle,
        WaveShape::Saw,
        WaveShape::Square,
        WaveShape::Sine,
        WaveShape::Organ,
    ];
    const WORDS: &'static [&'static str] =
        &[spec::TRIANGLE, spec::SAW, spec::SQUARE, spec::SINE, spec::ORGAN];
}

#[derive(Clone, Debug, PartialEq)]
pub struct PocketOscillators {
    chip_voice: Chosen<ChipChannel>,
    duty: Chosen<Duty>,
    wave_shape: Chosen<WaveShape>,
    noise: Chosen<NoiseLength>,
    sweep_pace: Whole,
    sweep_direction: Chosen<SweepDirection>,
    sweep_step: Whole,
    detuning: DetuneAndFine,
}

impl PocketOscillators {
    pub fn chip_voice(&self) -> ChipChannel {
        self.chip_voice.played()
    }

    pub fn set_chip_voice(&mut self, voice: Option<ChipChannel>) -> Result<(), Refusal> {
        self.chip_voice.set(voice)
    }

    pub fn duty(&self) -> Duty {
        self.duty.played()
    }

    pub fn set_duty(&mut self, duty: Option<Duty>) -> Result<(), Refusal> {
        self.duty.set(duty)
    }

    pub fn wave_shape(&self) -> WaveShape {
        self.wave_shape.played()
    }

    pub fn set_wave_shape(&mut self, shape: Option<WaveShape>) -> Result<(), Refusal> {
        self.wave_shape.set(shape)
    }

    pub fn noise(&self) -> NoiseLength {
        self.noise.played()
    }

    pub fn set_noise(&mut self, length: Option<NoiseLength>) -> Result<(), Refusal> {
        self.noise.set(length)
    }

    /// How many of the chip's sweep ticks pass between steps of the sweep, 0 holding the pitch.
    pub fn sweep_pace(&self) -> i64 {
        self.sweep_pace.played()
    }

    pub fn set_sweep_pace(&mut self, ticks: Option<i64>) -> Result<(), Refusal> {
        self.sweep_pace.set(ticks)
    }

    pub fn sweep_direction(&self) -> SweepDirection {
        self.sweep_direction.played()
    }

    pub fn set_sweep_direction(
        &mut self,
        direction: Option<SweepDirection>,
    ) -> Result<(), Refusal> {
        self.sweep_direction.set(direction)
    }

    /// The shift of the chip's period register each step of the sweep moves it by.
    pub fn sweep_step(&self) -> i64 {
        self.sweep_step.played()
    }

    pub fn set_sweep_step(&mut self, shift: Option<i64>) -> Result<(), Refusal> {
        self.sweep_step.set(shift)
    }

    pub fn detuning(&self) -> &DetuneAndFine {
        &self.detuning
    }

    pub fn detuning_mut(&mut self) -> &mut DetuneAndFine {
        &mut self.detuning
    }
}

impl SavedObject for PocketOscillators {
    fn from_data(data: &Data) -> PocketOscillators {
        PocketOscillators {
            chip_voice: Chosen::read(&CHIP_VOICE, data),
            duty: Chosen::read(&DUTY, data),
            wave_shape: Chosen::read(&WAVE_SHAPE, data),
            noise: Chosen::read(&NOISE, data),
            sweep_pace: Whole::read(&SWEEP_PACE, data),
            sweep_direction: Chosen::read(&SWEEP_DIRECTION, data),
            sweep_step: Whole::read(&SWEEP_STEP, data),
            detuning: DetuneAndFine::read(data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.chip_voice.write(&mut written);
        self.duty.write(&mut written);
        self.wave_shape.write(&mut written);
        self.noise.write(&mut written);
        self.sweep_pace.write(&mut written);
        self.sweep_direction.write(&mut written);
        self.sweep_step.write(&mut written);
        self.detuning.write(&mut written);
        part_data(spec::POCKET, written)
    }

    fn tabs(&self) -> Vec<Tab<PocketOscillators, ()>> {
        type Pocket = PocketOscillators;
        let mut rows = vec![
            self.chip_voice.row(|pocket: &Pocket| &pocket.chip_voice, Pocket::set_chip_voice),
            self.duty.row(|pocket: &Pocket| &pocket.duty, Pocket::set_duty),
            self.wave_shape.row(|pocket: &Pocket| &pocket.wave_shape, Pocket::set_wave_shape),
            self.noise.row(|pocket: &Pocket| &pocket.noise, Pocket::set_noise),
            self.sweep_pace.row(|pocket: &Pocket| &pocket.sweep_pace, Pocket::set_sweep_pace),
            self.sweep_direction
                .row(|pocket: &Pocket| &pocket.sweep_direction, Pocket::set_sweep_direction),
            self.sweep_step.row(|pocket: &Pocket| &pocket.sweep_step, Pocket::set_sweep_step),
        ];
        rows.extend(self.detuning.rows(Pocket::detuning, Pocket::detuning_mut));
        oscillators_tab(vec![column(None, rows)])
    }
}

impl OscillatorSettings for PocketOscillators {
    fn compiled(&self, rate: f64) -> CompiledOscillators {
        super::compiled(self, rate)
    }

    fn tuning_cents(&self) -> f64 {
        self.detuning.cents()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn the_pockets_settings_come_back_from_their_data_with_defaults_left_out() {
        let (pace, cents) = (5, -12);
        let swept_up = part_of(
            spec::POCKET,
            &[
                (spec::DUTY, Data::text(crate::constants::file_format::DutyWords::HALF)),
                (spec::SWEEP_PACE, Data::whole(pace)),
                (
                    spec::SWEEP_DIRECTION,
                    Data::text(crate::constants::file_format::ChipDirection::UP),
                ),
                (spec::DETUNE, Data::whole(cents)),
            ],
        );
        a_round_trip_keeps_what_is_set::<PocketOscillators>(&swept_up);
        let defaults = part_of(spec::POCKET, &[(spec::CHIP_VOICE, Data::text(spec::PULSE))]);
        assert_eq!(PocketOscillators::from_data(&defaults).to_data(), part_of(spec::POCKET, &[]));
    }

    #[test]
    fn the_pockets_sweep_refuses_a_pace_past_its_slowest() {
        let mut pocket = PocketOscillators::from_data(&part_of(spec::POCKET, &[]));
        let (slowest, past_it) = (7, 8);
        assert!(pocket.set_sweep_pace(Some(slowest)).is_ok());
        assert!(pocket.set_sweep_pace(Some(past_it)).is_err());
        assert_eq!(pocket.sweep_pace(), slowest);
    }
}
