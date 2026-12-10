// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Wow & Flutter's settings as an object: its Machine, how much each of its movements sways the tape, whether its two
//! sides sway apart, and its block's Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;
use llamatron_core::editing::word::Word;

use super::{
    constants, CATCHES, DRIFT, FLUTTER, MACHINE, SCRAPE, STEREO, UNEVEN, WOW, WOW_FLUTTER,
};
use crate::dsp::tape_transport::{Machine, Movement, CASSETTE, HOME_REEL, PORTABLE, STUDIO_REEL};
use crate::effects::{effect_tab, MIX};
use crate::settings::{part_data, Chosen, Flag, Whole, Written};

/// The tape machine whose transport sways the sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TapeMachine {
    StudioReel,
    HomeReel,
    Cassette,
    Portable,
}

impl Word for TapeMachine {
    const ALL: &'static [TapeMachine] = &[
        TapeMachine::StudioReel,
        TapeMachine::HomeReel,
        TapeMachine::Cassette,
        TapeMachine::Portable,
    ];
    const WORDS: &'static [&'static str] =
        &[constants::STUDIO_REEL, constants::HOME_REEL, constants::CASSETTE, constants::PORTABLE];
}

impl TapeMachine {
    /// How the machine's transport moves its tape.
    pub fn transport(self) -> &'static Machine {
        match self {
            TapeMachine::StudioReel => &STUDIO_REEL,
            TapeMachine::HomeReel => &HOME_REEL,
            TapeMachine::Cassette => &CASSETTE,
            TapeMachine::Portable => &PORTABLE,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WowFlutterEffect {
    machine: Chosen<TapeMachine>,
    wow: Whole,
    flutter: Whole,
    uneven: Whole,
    drift: Whole,
    scrape: Whole,
    catches: Whole,
    stereo: Flag,
    mix: Whole,
}

impl WowFlutterEffect {
    pub fn machine(&self) -> TapeMachine {
        self.machine.played()
    }

    pub fn set_machine(&mut self, machine: Option<TapeMachine>) -> Result<(), Refusal> {
        self.machine.set(machine)
    }

    /// How much its slow sway moves the pitch, in percent.
    pub fn wow(&self) -> i64 {
        self.wow.played()
    }

    pub fn set_wow(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.wow.set(percent)
    }

    /// How much its fast flutter moves the pitch, in percent.
    pub fn flutter(&self) -> i64 {
        self.flutter.played()
    }

    pub fn set_flutter(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.flutter.set(percent)
    }

    /// How unevenly its sway runs, in percent.
    pub fn uneven(&self) -> i64 {
        self.uneven.played()
    }

    pub fn set_uneven(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.uneven.set(percent)
    }

    /// How far its speed drifts over time, in percent.
    pub fn drift(&self) -> i64 {
        self.drift.played()
    }

    pub fn set_drift(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.drift.set(percent)
    }

    /// How much its tape scrapes, in percent.
    pub fn scrape(&self) -> i64 {
        self.scrape.played()
    }

    pub fn set_scrape(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.scrape.set(percent)
    }

    /// How often its tape catches, in percent.
    pub fn catches(&self) -> i64 {
        self.catches.played()
    }

    pub fn set_catches(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.catches.set(percent)
    }

    /// Whether its two sides sway apart.
    pub fn stereo(&self) -> bool {
        self.stereo.played()
    }

    pub fn set_stereo(&mut self, apart: Option<bool>) {
        self.stereo.set(apart);
    }

    /// How much of it is mixed in, in percent.
    pub fn mix(&self) -> i64 {
        self.mix.played()
    }

    pub fn set_mix(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.mix.set(percent)
    }

    /// How much each of its movements sways the tape, each a share from 0 to 1.
    pub fn movement(&self) -> Movement {
        let share = |held: &Whole| held.as_read().clamp(0.0, 1.0);
        Movement {
            wow: share(&self.wow),
            flutter: share(&self.flutter),
            uneven: share(&self.uneven),
            drift: share(&self.drift),
            scrape: share(&self.scrape),
            catches: share(&self.catches),
        }
    }

    /// The movements it holds, in its description's order.
    fn movements(&self) -> Vec<Whole> {
        vec![self.wow, self.flutter, self.uneven, self.drift, self.scrape, self.catches]
    }
}

impl Edited for WowFlutterEffect {
    fn from_data(data: &Data) -> WowFlutterEffect {
        WowFlutterEffect {
            machine: Chosen::read(&MACHINE, data),
            wow: Whole::read(&WOW, data),
            flutter: Whole::read(&FLUTTER, data),
            uneven: Whole::read(&UNEVEN, data),
            drift: Whole::read(&DRIFT, data),
            scrape: Whole::read(&SCRAPE, data),
            catches: Whole::read(&CATCHES, data),
            stereo: Flag::read(&STEREO, data),
            mix: Whole::read_in(&WOW_FLUTTER, &MIX, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.machine.write(&mut written);
        for setting in self.movements() {
            setting.write(&mut written);
        }
        self.stereo.write(&mut written);
        self.mix.write(&mut written);
        part_data(constants::NAME, written)
    }

    fn tabs(&self) -> Vec<Tab<WowFlutterEffect, ()>> {
        effect_tab(vec![
            self.machine.row(|o: &WowFlutterEffect| &o.machine, |o, v| o.set_machine(v)),
            self.wow.row(|o: &WowFlutterEffect| &o.wow, |o, v| o.set_wow(v)),
            self.flutter.row(|o: &WowFlutterEffect| &o.flutter, |o, v| o.set_flutter(v)),
            self.uneven.row(|o: &WowFlutterEffect| &o.uneven, |o, v| o.set_uneven(v)),
            self.drift.row(|o: &WowFlutterEffect| &o.drift, |o, v| o.set_drift(v)),
            self.scrape.row(|o: &WowFlutterEffect| &o.scrape, |o, v| o.set_scrape(v)),
            self.catches.row(|o: &WowFlutterEffect| &o.catches, |o, v| o.set_catches(v)),
            self.stereo.row(|o: &WowFlutterEffect| &o.stereo, |o, v| o.set_stereo(v)),
            self.mix.row(|o: &WowFlutterEffect| &o.mix, |o, v| o.set_mix(v)),
        ])
    }
}

#[cfg(test)]
mod settings_tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn wow_and_flutters_settings_come_back_from_their_data_with_defaults_left_out() {
        let heavy = 90;
        let set = part_of(
            constants::NAME,
            &[
                (constants::MACHINE, Data::text(constants::PORTABLE)),
                (constants::WOW, Data::whole(heavy)),
            ],
        );
        a_round_trip_keeps_what_is_set::<WowFlutterEffect>(&set);
        let starting = WowFlutterEffect::from_data(&part_of(constants::NAME, &[]));
        assert_eq!(starting.to_data(), part_of(constants::NAME, &[]));
    }

    #[test]
    fn wow_and_flutters_scrape_refuses_more_than_full() {
        let mut tape = WowFlutterEffect::from_data(&part_of(constants::NAME, &[]));
        let (full, past_it) = (100, 101);
        assert!(tape.set_scrape(Some(full)).is_ok());
        assert!(tape.set_scrape(Some(past_it)).is_err());
        assert_eq!(tape.scrape(), full);
    }
}
