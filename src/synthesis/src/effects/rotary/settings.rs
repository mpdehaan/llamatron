// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Rotary's settings as an object: its Speed and the drum's, how fast it changes speed, its amplifier's Drive, its
//! microphones' Distance and Width, the horn against the drum, and its block's Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;
use llamatron_core::editing::word::Word;

use super::{
    constants, DrumSpeed, ACCELERATION, BALANCE, DISTANCE, DRIVE, DRUM_SPEED, ROTARY, SPEED, WIDTH,
};
use crate::constants::spec;
use crate::effects::{effect_tab, MIX};
use crate::settings::{part_data, Chosen, Whole, Written};

impl Word for DrumSpeed {
    const ALL: &'static [DrumSpeed] = &[DrumSpeed::WithHorn, DrumSpeed::Slow, DrumSpeed::Stopped];
    const WORDS: &'static [&'static str] =
        &[constants::WITH_HORN, constants::DRUM_SLOW, constants::DRUM_STOPPED];
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RotaryEffect {
    speed: Whole,
    drum_speed: Chosen<DrumSpeed>,
    acceleration: Whole,
    drive: Whole,
    distance: Whole,
    width: Whole,
    balance: Whole,
    mix: Whole,
}

impl RotaryEffect {
    /// The horn's speed: stopped, slow or fast.
    pub fn speed(&self) -> i64 {
        self.speed.played()
    }

    pub fn set_speed(&mut self, step: Option<i64>) -> Result<(), Refusal> {
        self.speed.set(step)
    }

    pub fn drum_speed(&self) -> DrumSpeed {
        self.drum_speed.played()
    }

    pub fn set_drum_speed(&mut self, speed: Option<DrumSpeed>) -> Result<(), Refusal> {
        self.drum_speed.set(speed)
    }

    /// How fast it changes speed, in percent, from slow to quick.
    pub fn acceleration(&self) -> i64 {
        self.acceleration.played()
    }

    pub fn set_acceleration(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.acceleration.set(percent)
    }

    /// How hard its amplifier is driven, in percent.
    pub fn drive(&self) -> i64 {
        self.drive.played()
    }

    pub fn set_drive(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.drive.set(percent)
    }

    /// How far its microphones stand, in percent, from near to far.
    pub fn distance(&self) -> i64 {
        self.distance.played()
    }

    pub fn set_distance(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.distance.set(percent)
    }

    /// How wide its microphones stand, in percent.
    pub fn width(&self) -> i64 {
        self.width.played()
    }

    pub fn set_width(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.width.set(percent)
    }

    /// The horn against the drum, in percent either way.
    pub fn balance(&self) -> i64 {
        self.balance.played()
    }

    pub fn set_balance(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.balance.set(percent)
    }

    /// How much of it is mixed in, in percent.
    pub fn mix(&self) -> i64 {
        self.mix.played()
    }

    pub fn set_mix(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.mix.set(percent)
    }
}

impl Edited for RotaryEffect {
    fn from_data(data: &Data) -> RotaryEffect {
        RotaryEffect {
            speed: Whole::read(&SPEED, data),
            drum_speed: Chosen::read(&DRUM_SPEED, data),
            acceleration: Whole::read(&ACCELERATION, data),
            drive: Whole::read(&DRIVE, data),
            distance: Whole::read(&DISTANCE, data),
            width: Whole::read(&WIDTH, data),
            balance: Whole::read(&BALANCE, data),
            mix: Whole::read_in(&ROTARY, &MIX, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.speed.write(&mut written);
        self.drum_speed.write(&mut written);
        for setting in
            [self.acceleration, self.drive, self.distance, self.width, self.balance, self.mix]
        {
            setting.write(&mut written);
        }
        part_data(spec::ROTARY, written)
    }

    fn tabs(&self) -> Vec<Tab<RotaryEffect, ()>> {
        effect_tab(vec![
            self.speed.row(|o: &RotaryEffect| &o.speed, |o, v| o.set_speed(v)),
            self.drum_speed.row(|o: &RotaryEffect| &o.drum_speed, |o, v| o.set_drum_speed(v)),
            self.acceleration.row(|o: &RotaryEffect| &o.acceleration, |o, v| o.set_acceleration(v)),
            self.drive.row(|o: &RotaryEffect| &o.drive, |o, v| o.set_drive(v)),
            self.distance.row(|o: &RotaryEffect| &o.distance, |o, v| o.set_distance(v)),
            self.width.row(|o: &RotaryEffect| &o.width, |o, v| o.set_width(v)),
            self.balance.row(|o: &RotaryEffect| &o.balance, |o, v| o.set_balance(v)),
            self.mix.row(|o: &RotaryEffect| &o.mix, |o, v| o.set_mix(v)),
        ])
    }
}

#[cfg(test)]
mod settings_tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn a_rotarys_settings_come_back_from_their_data_with_defaults_left_out() {
        let lean_to_the_drum = -30;
        let set = part_of(
            spec::ROTARY,
            &[
                (constants::DRUM_SPEED, Data::text(constants::DRUM_STOPPED)),
                (constants::BALANCE, Data::whole(lean_to_the_drum)),
            ],
        );
        a_round_trip_keeps_what_is_set::<RotaryEffect>(&set);
        let starting = RotaryEffect::from_data(&part_of(spec::ROTARY, &[]));
        assert_eq!(starting.to_data(), part_of(spec::ROTARY, &[]));
    }

    #[test]
    fn a_rotarys_speed_refuses_past_fast() {
        let mut rotary = RotaryEffect::from_data(&part_of(spec::ROTARY, &[]));
        assert!(rotary.set_speed(Some(constants::FAST)).is_ok());
        assert!(rotary.set_speed(Some(constants::FAST + 1)).is_err());
        assert_eq!(rotary.speed(), constants::FAST);
    }
}
