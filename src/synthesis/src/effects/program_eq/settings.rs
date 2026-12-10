// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Program EQ's settings as an object: its low band's frequency, boost and attenuation, its high band's frequency,
//! boost, bandwidth and attenuation, its shelf, and its block's Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;

use super::{
    constants, text, BANDWIDTH, HIGH_ATTEN, HIGH_BOOST, HIGH_FREQ, LOW_ATTEN, LOW_BOOST, LOW_FREQ,
    PROGRAM_EQ, SHELF,
};
use crate::effects::{effect_columns_tab, MIX};
use crate::settings::{part_data, Whole, Written};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProgramEqEffect {
    low_freq: Whole,
    low_boost: Whole,
    low_atten: Whole,
    high_freq: Whole,
    high_boost: Whole,
    bandwidth: Whole,
    high_atten: Whole,
    shelf: Whole,
    mix: Whole,
}

impl ProgramEqEffect {
    /// The low band's frequency, in hertz.
    pub fn low_freq(&self) -> i64 {
        self.low_freq.played()
    }

    pub fn set_low_freq(&mut self, hertz: Option<i64>) -> Result<(), Refusal> {
        self.low_freq.set(hertz)
    }

    /// How far the low band is boosted, in percent of its knob.
    pub fn low_boost(&self) -> i64 {
        self.low_boost.played()
    }

    pub fn set_low_boost(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.low_boost.set(percent)
    }

    /// How far the low band is attenuated, in percent of its knob.
    pub fn low_atten(&self) -> i64 {
        self.low_atten.played()
    }

    pub fn set_low_atten(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.low_atten.set(percent)
    }

    /// The high band's frequency, in hertz.
    pub fn high_freq(&self) -> i64 {
        self.high_freq.played()
    }

    pub fn set_high_freq(&mut self, hertz: Option<i64>) -> Result<(), Refusal> {
        self.high_freq.set(hertz)
    }

    /// How far the high band is boosted, in percent of its knob.
    pub fn high_boost(&self) -> i64 {
        self.high_boost.played()
    }

    pub fn set_high_boost(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.high_boost.set(percent)
    }

    /// How wide the high boost is, in percent of its knob, from sharp to broad.
    pub fn bandwidth(&self) -> i64 {
        self.bandwidth.played()
    }

    pub fn set_bandwidth(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.bandwidth.set(percent)
    }

    /// How far the high shelf is attenuated, in percent of its knob.
    pub fn high_atten(&self) -> i64 {
        self.high_atten.played()
    }

    pub fn set_high_atten(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.high_atten.set(percent)
    }

    /// Where the high attenuation's shelf starts, in hertz.
    pub fn shelf(&self) -> i64 {
        self.shelf.played()
    }

    pub fn set_shelf(&mut self, hertz: Option<i64>) -> Result<(), Refusal> {
        self.shelf.set(hertz)
    }

    /// How much of it is mixed in, in percent.
    pub fn mix(&self) -> i64 {
        self.mix.played()
    }

    pub fn set_mix(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.mix.set(percent)
    }
}

impl Edited for ProgramEqEffect {
    fn from_data(data: &Data) -> ProgramEqEffect {
        ProgramEqEffect {
            low_freq: Whole::read(&LOW_FREQ, data),
            low_boost: Whole::read(&LOW_BOOST, data),
            low_atten: Whole::read(&LOW_ATTEN, data),
            high_freq: Whole::read(&HIGH_FREQ, data),
            high_boost: Whole::read(&HIGH_BOOST, data),
            bandwidth: Whole::read(&BANDWIDTH, data),
            high_atten: Whole::read(&HIGH_ATTEN, data),
            shelf: Whole::read(&SHELF, data),
            mix: Whole::read_in(&PROGRAM_EQ, &MIX, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        let settings = [
            self.low_freq,
            self.low_boost,
            self.low_atten,
            self.high_freq,
            self.high_boost,
            self.bandwidth,
            self.high_atten,
            self.shelf,
            self.mix,
        ];
        for setting in settings {
            setting.write(&mut written);
        }
        part_data(constants::NAME, written)
    }

    fn tabs(&self) -> Vec<Tab<ProgramEqEffect, ()>> {
        effect_columns_tab(vec![
            (
                Some(text::MSG_LOW_HEADING),
                vec![
                    self.low_freq.row(|o: &ProgramEqEffect| &o.low_freq, |o, v| o.set_low_freq(v)),
                    self.low_boost
                        .row(|o: &ProgramEqEffect| &o.low_boost, |o, v| o.set_low_boost(v)),
                    self.low_atten
                        .row(|o: &ProgramEqEffect| &o.low_atten, |o, v| o.set_low_atten(v)),
                    self.mix.row(|o: &ProgramEqEffect| &o.mix, |o, v| o.set_mix(v)),
                ],
            ),
            (
                Some(text::MSG_HIGH_HEADING),
                vec![
                    self.high_freq
                        .row(|o: &ProgramEqEffect| &o.high_freq, |o, v| o.set_high_freq(v)),
                    self.high_boost
                        .row(|o: &ProgramEqEffect| &o.high_boost, |o, v| o.set_high_boost(v)),
                    self.bandwidth
                        .row(|o: &ProgramEqEffect| &o.bandwidth, |o, v| o.set_bandwidth(v)),
                    self.high_atten
                        .row(|o: &ProgramEqEffect| &o.high_atten, |o, v| o.set_high_atten(v)),
                    self.shelf.row(|o: &ProgramEqEffect| &o.shelf, |o, v| o.set_shelf(v)),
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
    fn a_program_eqs_settings_come_back_from_their_data_with_defaults_left_out() {
        let (boosted, low_freq) = (60, 100);
        let set = part_of(
            constants::NAME,
            &[
                (constants::LOW_FREQ, Data::whole(low_freq)),
                (constants::LOW_BOOST, Data::whole(boosted)),
            ],
        );
        a_round_trip_keeps_what_is_set::<ProgramEqEffect>(&set);
        let starting = ProgramEqEffect::from_data(&part_of(constants::NAME, &[]));
        assert_eq!(starting.to_data(), part_of(constants::NAME, &[]));
    }

    #[test]
    fn a_program_eqs_shelf_refuses_a_frequency_it_does_not_offer() {
        let mut eq = ProgramEqEffect::from_data(&part_of(constants::NAME, &[]));
        let (offered, not_offered) = (10000, 9000);
        assert!(eq.set_shelf(Some(offered)).is_ok());
        assert!(eq.set_shelf(Some(not_offered)).is_err());
        assert_eq!(eq.shelf(), offered);
    }
}
