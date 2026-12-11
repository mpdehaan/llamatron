// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! PowerCart's settings as an object: its chip's Voice, the pulse's Duty, the noise's length, the chip's tuning and the
//! console's tone, its Detune and Fine, and the pulse's sweep: its Pace, Direction, Step and Channel.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::shown::Visibility;
use llamatron_core::editing::tab::Tab;
use llamatron_core::editing::word::ClosedSet;

use super::{text, CHANNEL, CHIP_TUNING, CONSOLE_TONE, DIRECTION, DUTY, NOISE, PACE, STEP, VOICE};
use crate::constants::spec;
use crate::settings::{part_data, Chosen, Flag, Whole, Written};
use crate::synth::oscillators::chip::{Duty, NoiseLength, SweepDirection};
use crate::synth::oscillators::detuning::DetuneAndFine;
use crate::synth::oscillators::{column, oscillators_tab, CompiledOscillators, OscillatorSettings};

/// The console chip's voices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CartChannel {
    Pulse,
    Triangle,
    Noise,
}

impl ClosedSet for CartChannel {
    const ALL: &'static [CartChannel] =
        &[CartChannel::Pulse, CartChannel::Triangle, CartChannel::Noise];
    const WORDS: &'static [&'static str] = &[spec::PULSE, spec::TRIANGLE, spec::NOISE];
}

/// Which of the chip's two pulse channels the sweep is: the first sweeps up a period further than the second.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    First,
    Second,
}

impl ClosedSet for Channel {
    const ALL: &'static [Channel] = &[Channel::First, Channel::Second];
    const WORDS: &'static [&'static str] = &[spec::FIRST, spec::SECOND];
}

#[derive(Clone, Debug, PartialEq)]
pub struct PowerCartOscillators {
    voice: Chosen<CartChannel>,
    duty: Chosen<Duty>,
    noise: Chosen<NoiseLength>,
    pace: Whole,
    direction: Chosen<SweepDirection>,
    step: Whole,
    channel: Chosen<Channel>,
    chip_tuning: Flag,
    console_tone: Flag,
    detuning: DetuneAndFine,
}

impl PowerCartOscillators {
    pub fn voice(&self) -> CartChannel {
        self.voice.played()
    }

    pub fn set_voice(&mut self, voice: Option<CartChannel>) -> Result<(), Refusal> {
        self.voice.set(voice)
    }

    pub fn duty(&self) -> Duty {
        self.duty.played()
    }

    pub fn set_duty(&mut self, duty: Option<Duty>) -> Result<(), Refusal> {
        self.duty.set(duty)
    }

    pub fn noise(&self) -> NoiseLength {
        self.noise.played()
    }

    pub fn set_noise(&mut self, length: Option<NoiseLength>) -> Result<(), Refusal> {
        self.noise.set(length)
    }

    /// How many half frames pass between steps of the sweep, 0 holding the pitch.
    pub fn pace(&self) -> i64 {
        self.pace.played()
    }

    pub fn set_pace(&mut self, half_frames: Option<i64>) -> Result<(), Refusal> {
        self.pace.set(half_frames)
    }

    pub fn direction(&self) -> SweepDirection {
        self.direction.played()
    }

    pub fn set_direction(&mut self, direction: Option<SweepDirection>) -> Result<(), Refusal> {
        self.direction.set(direction)
    }

    /// The shift of the pulse's period each step of the sweep moves it by.
    pub fn step(&self) -> i64 {
        self.step.played()
    }

    pub fn set_step(&mut self, shift: Option<i64>) -> Result<(), Refusal> {
        self.step.set(shift)
    }

    pub fn channel(&self) -> Channel {
        self.channel.played()
    }

    pub fn set_channel(&mut self, channel: Option<Channel>) -> Result<(), Refusal> {
        self.channel.set(channel)
    }

    /// Whether notes play at the pitches the chip's periods reach, rather than exactly.
    pub fn is_chip_tuning(&self) -> bool {
        self.chip_tuning.played()
    }

    pub fn set_chip_tuning(&mut self, on: Option<bool>) {
        self.chip_tuning.set(on);
    }

    /// Whether the voice plays through the console's output filters.
    pub fn has_console_tone(&self) -> bool {
        self.console_tone.played()
    }

    pub fn set_console_tone(&mut self, on: Option<bool>) {
        self.console_tone.set(on);
    }

    pub fn detuning(&self) -> &DetuneAndFine {
        &self.detuning
    }

    pub fn detuning_mut(&mut self) -> &mut DetuneAndFine {
        &mut self.detuning
    }

    fn plays_pulse(&self) -> bool {
        self.voice() == CartChannel::Pulse
    }

    fn plays_noise(&self) -> bool {
        self.voice() == CartChannel::Noise
    }
}

impl SavedObject for PowerCartOscillators {
    fn from_data(data: &Data) -> PowerCartOscillators {
        PowerCartOscillators {
            voice: Chosen::read(&VOICE, data),
            duty: Chosen::read(&DUTY, data),
            noise: Chosen::read(&NOISE, data),
            pace: Whole::read(&PACE, data),
            direction: Chosen::read(&DIRECTION, data),
            step: Whole::read(&STEP, data),
            channel: Chosen::read(&CHANNEL, data),
            chip_tuning: Flag::read(&CHIP_TUNING, data),
            console_tone: Flag::read(&CONSOLE_TONE, data),
            detuning: DetuneAndFine::read(data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.voice.write(&mut written);
        self.duty.write(&mut written);
        self.noise.write(&mut written);
        self.pace.write(&mut written);
        self.direction.write(&mut written);
        self.step.write(&mut written);
        self.channel.write(&mut written);
        self.chip_tuning.write(&mut written);
        self.console_tone.write(&mut written);
        self.detuning.write(&mut written);
        part_data(spec::POWER_CART, written)
    }

    fn tabs(&self) -> Vec<Tab<PowerCartOscillators, ()>> {
        type Cart = PowerCartOscillators;
        let mut duty = self.duty.row(|cart: &Cart| &cart.duty, Cart::set_duty);
        duty.shown = Visibility::when(Cart::plays_pulse);
        let mut noise = self.noise.row(|cart: &Cart| &cart.noise, Cart::set_noise);
        noise.shown = Visibility::when(Cart::plays_noise);
        let mut chip = vec![
            self.voice.row(|cart: &Cart| &cart.voice, Cart::set_voice),
            duty,
            noise,
            self.chip_tuning.row(|cart: &Cart| &cart.chip_tuning, Cart::set_chip_tuning),
            self.console_tone.row(|cart: &Cart| &cart.console_tone, Cart::set_console_tone),
        ];
        chip.extend(self.detuning.rows(Cart::detuning, Cart::detuning_mut));
        let mut sweep = vec![
            self.pace.row(|cart: &Cart| &cart.pace, Cart::set_pace),
            self.direction.row(|cart: &Cart| &cart.direction, Cart::set_direction),
            self.step.row(|cart: &Cart| &cart.step, Cart::set_step),
            self.channel.row(|cart: &Cart| &cart.channel, Cart::set_channel),
        ];
        for row in &mut sweep {
            row.shown = Visibility::when(Cart::plays_pulse);
        }
        oscillators_tab(vec![
            column(Some(text::MSG_CHIP_HEADING), chip),
            column(Some(text::MSG_SWEEP_HEADING), sweep),
        ])
    }
}

impl OscillatorSettings for PowerCartOscillators {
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
    fn power_carts_settings_come_back_from_their_data_with_defaults_left_out() {
        let pace = 4;
        let swept = part_of(
            spec::POWER_CART,
            &[
                (spec::SWEEP_PACE, Data::whole(pace)),
                (spec::CHANNEL, Data::text(spec::SECOND)),
                (spec::CONSOLE_TONE, Data::Bool(false)),
            ],
        );
        a_round_trip_keeps_what_is_set::<PowerCartOscillators>(&swept);
        let defaults = part_of(spec::POWER_CART, &[(spec::CHIP_TUNING, Data::Bool(true))]);
        assert_eq!(
            PowerCartOscillators::from_data(&defaults).to_data(),
            part_of(spec::POWER_CART, &[])
        );
    }

    #[test]
    fn power_carts_sweep_refuses_a_step_past_its_largest() {
        let mut cart = PowerCartOscillators::from_data(&part_of(spec::POWER_CART, &[]));
        let (largest, past_it) = (7, 8);
        assert!(cart.set_step(Some(largest)).is_ok());
        assert!(cart.set_step(Some(past_it)).is_err());
        assert_eq!(cart.step(), largest);
    }
}
