// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tape's settings as an object: its Drive, Speed and Bump, whether it is stereo, its service's Wow, Flutter, Asperity,
//! Hiss, Wear and Dropouts, and its block's Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;
use llamatron_core::editing::word::Word;

use super::{
    constants, text, ASPERITY, BUMP, DRIVE, DROPOUTS, FLUTTER, HISS, SPEED, STEREO, TAPE, WEAR, WOW,
};
use crate::effects::{effect_columns_tab, MIX};
use crate::settings::{part_data, Chosen, Flag, Whole, Written};

/// How fast the tape runs, in inches a second.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TapeSpeed {
    Slow,
    Middle,
    Fast,
}

impl Word for TapeSpeed {
    const ALL: &'static [TapeSpeed] = &[TapeSpeed::Slow, TapeSpeed::Middle, TapeSpeed::Fast];
    const WORDS: &'static [&'static str] =
        &[constants::IPS_7, constants::IPS_15, constants::IPS_30];
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TapeEffect {
    drive: Whole,
    speed: Chosen<TapeSpeed>,
    bump: Whole,
    stereo: Flag,
    wow: Whole,
    flutter: Whole,
    asperity: Whole,
    hiss: Whole,
    wear: Whole,
    dropouts: Whole,
    mix: Whole,
}

impl TapeEffect {
    /// How hard the sound is driven onto the tape, in percent.
    pub fn drive(&self) -> i64 {
        self.drive.played()
    }

    pub fn set_drive(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.drive.set(percent)
    }

    pub fn speed(&self) -> TapeSpeed {
        self.speed.played()
    }

    pub fn set_speed(&mut self, speed: Option<TapeSpeed>) -> Result<(), Refusal> {
        self.speed.set(speed)
    }

    /// How much its head bumps the bass, in percent.
    pub fn bump(&self) -> i64 {
        self.bump.played()
    }

    pub fn set_bump(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.bump.set(percent)
    }

    /// Whether a mono sound reaching the tape becomes stereo.
    pub fn stereo(&self) -> bool {
        self.stereo.played()
    }

    pub fn set_stereo(&mut self, stereo: Option<bool>) {
        self.stereo.set(stereo);
    }

    /// How much its transport's slow sway moves the pitch, in percent.
    pub fn wow(&self) -> i64 {
        self.wow.played()
    }

    pub fn set_wow(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.wow.set(percent)
    }

    /// How much its transport's fast flutter moves the pitch, in percent.
    pub fn flutter(&self) -> i64 {
        self.flutter.played()
    }

    pub fn set_flutter(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.flutter.set(percent)
    }

    /// How much its tape's roughness grains the sound, in percent.
    pub fn asperity(&self) -> i64 {
        self.asperity.played()
    }

    pub fn set_asperity(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.asperity.set(percent)
    }

    /// How loud its hiss is, in percent.
    pub fn hiss(&self) -> i64 {
        self.hiss.played()
    }

    pub fn set_hiss(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.hiss.set(percent)
    }

    /// How worn its tape is, in percent.
    pub fn wear(&self) -> i64 {
        self.wear.played()
    }

    pub fn set_wear(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.wear.set(percent)
    }

    /// How often its sound drops out, in percent.
    pub fn dropouts(&self) -> i64 {
        self.dropouts.played()
    }

    pub fn set_dropouts(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.dropouts.set(percent)
    }

    /// How much of it is mixed in, in percent.
    pub fn mix(&self) -> i64 {
        self.mix.played()
    }

    pub fn set_mix(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.mix.set(percent)
    }

    /// Its service's settings, in its description's order.
    fn service(&self) -> Vec<Whole> {
        vec![self.wow, self.flutter, self.asperity, self.hiss, self.wear, self.dropouts]
    }
}

impl Edited for TapeEffect {
    fn from_data(data: &Data) -> TapeEffect {
        TapeEffect {
            drive: Whole::read(&DRIVE, data),
            speed: Chosen::read(&SPEED, data),
            bump: Whole::read(&BUMP, data),
            stereo: Flag::read(&STEREO, data),
            wow: Whole::read(&WOW, data),
            flutter: Whole::read(&FLUTTER, data),
            asperity: Whole::read(&ASPERITY, data),
            hiss: Whole::read(&HISS, data),
            wear: Whole::read(&WEAR, data),
            dropouts: Whole::read(&DROPOUTS, data),
            mix: Whole::read_in(&TAPE, &MIX, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.drive.write(&mut written);
        self.speed.write(&mut written);
        self.bump.write(&mut written);
        self.stereo.write(&mut written);
        for setting in self.service() {
            setting.write(&mut written);
        }
        self.mix.write(&mut written);
        part_data(constants::NAME, written)
    }

    fn tabs(&self) -> Vec<Tab<TapeEffect, ()>> {
        effect_columns_tab(vec![
            (
                None,
                vec![
                    self.drive.row(|o: &TapeEffect| &o.drive, |o, v| o.set_drive(v)),
                    self.speed.row(|o: &TapeEffect| &o.speed, |o, v| o.set_speed(v)),
                    self.bump.row(|o: &TapeEffect| &o.bump, |o, v| o.set_bump(v)),
                    self.stereo.row(|o: &TapeEffect| &o.stereo, |o, v| o.set_stereo(v)),
                    self.mix.row(|o: &TapeEffect| &o.mix, |o, v| o.set_mix(v)),
                ],
            ),
            (
                Some(text::MSG_SERVICE_HEADING),
                vec![
                    self.wow.row(|o: &TapeEffect| &o.wow, |o, v| o.set_wow(v)),
                    self.flutter.row(|o: &TapeEffect| &o.flutter, |o, v| o.set_flutter(v)),
                    self.asperity.row(|o: &TapeEffect| &o.asperity, |o, v| o.set_asperity(v)),
                    self.hiss.row(|o: &TapeEffect| &o.hiss, |o, v| o.set_hiss(v)),
                    self.wear.row(|o: &TapeEffect| &o.wear, |o, v| o.set_wear(v)),
                    self.dropouts.row(|o: &TapeEffect| &o.dropouts, |o, v| o.set_dropouts(v)),
                ],
            ),
        ])
    }
}

#[cfg(test)]
mod settings_tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn tapes_settings_come_back_from_their_data_with_defaults_left_out() {
        let worn = 60;
        let set = part_of(
            constants::NAME,
            &[
                (constants::SPEED, Data::text(constants::IPS_30)),
                (constants::WEAR, Data::whole(worn)),
            ],
        );
        a_round_trip_keeps_what_is_set::<TapeEffect>(&set);
        let starting = TapeEffect::from_data(&part_of(constants::NAME, &[]));
        assert_eq!(starting.to_data(), part_of(constants::NAME, &[]));
    }

    #[test]
    fn tapes_hiss_refuses_more_than_full() {
        let mut tape = TapeEffect::from_data(&part_of(constants::NAME, &[]));
        let (full, past_it) = (100, 101);
        assert!(tape.set_hiss(Some(full)).is_ok());
        assert!(tape.set_hiss(Some(past_it)).is_err());
        assert_eq!(tape.hiss(), full);
    }
}
