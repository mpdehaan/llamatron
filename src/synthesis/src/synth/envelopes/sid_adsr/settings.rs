// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The SID ADSR's settings as an object: the steps of the chip's tables its Attack, Decay, Sustain and Release take.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;

use super::{sid_adsr, SidSteps, ATTACK, DECAY, RELEASE, SUSTAIN};
use crate::constants::spec;
use crate::settings::{part_data, Whole, Written};
use crate::synth::envelopes::{envelope_tab, EnvelopePart};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SidAdsrEnvelope {
    attack: Whole,
    decay: Whole,
    sustain: Whole,
    release: Whole,
}

impl SidAdsrEnvelope {
    /// The step of the chip's rate table its attack takes, from 0 to 15.
    pub fn attack(&self) -> i64 {
        self.attack.played()
    }

    pub fn set_attack(&mut self, step: Option<i64>) -> Result<(), Refusal> {
        self.attack.set(step)
    }

    /// The step of the chip's rate table its decay takes, from 0 to 15.
    pub fn decay(&self) -> i64 {
        self.decay.played()
    }

    pub fn set_decay(&mut self, step: Option<i64>) -> Result<(), Refusal> {
        self.decay.set(step)
    }

    /// Its sustain level, of the chip's sixteen, from 0 to 15.
    pub fn sustain(&self) -> i64 {
        self.sustain.played()
    }

    pub fn set_sustain(&mut self, level: Option<i64>) -> Result<(), Refusal> {
        self.sustain.set(level)
    }

    /// The step of the chip's rate table its release takes, from 0 to 15.
    pub fn release(&self) -> i64 {
        self.release.played()
    }

    pub fn set_release(&mut self, step: Option<i64>) -> Result<(), Refusal> {
        self.release.set(step)
    }

    /// The envelope as the voice plays it.
    pub fn compiled(&self) -> EnvelopePart {
        sid_adsr(SidSteps {
            attack: self.attack.as_read(),
            decay: self.decay.as_read(),
            sustain: self.sustain.as_read(),
            release: self.release.as_read(),
        })
    }
}

impl Edited for SidAdsrEnvelope {
    fn from_data(data: &Data) -> SidAdsrEnvelope {
        SidAdsrEnvelope {
            attack: Whole::read(&ATTACK, data),
            decay: Whole::read(&DECAY, data),
            sustain: Whole::read(&SUSTAIN, data),
            release: Whole::read(&RELEASE, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        for setting in [self.attack, self.decay, self.sustain, self.release] {
            setting.write(&mut written);
        }
        part_data(spec::SID_ADSR, written)
    }

    fn tabs(&self) -> Vec<Tab<SidAdsrEnvelope, ()>> {
        envelope_tab(vec![
            self.attack.row(|o: &SidAdsrEnvelope| &o.attack, |o, v| o.set_attack(v)),
            self.decay.row(|o: &SidAdsrEnvelope| &o.decay, |o, v| o.set_decay(v)),
            self.sustain.row(|o: &SidAdsrEnvelope| &o.sustain, |o, v| o.set_sustain(v)),
            self.release.row(|o: &SidAdsrEnvelope| &o.release, |o, v| o.set_release(v)),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn a_sid_adsrs_settings_come_back_from_their_data_with_defaults_left_out() {
        let (slow, low) = (12, 3);
        let set = part_of(
            spec::SID_ADSR,
            &[(spec::ATTACK, Data::whole(slow)), (spec::SUSTAIN, Data::whole(low))],
        );
        a_round_trip_keeps_what_is_set::<SidAdsrEnvelope>(&set);
        let starting = SidAdsrEnvelope::from_data(&part_of(spec::SID_ADSR, &[]));
        assert_eq!(starting.to_data(), part_of(spec::SID_ADSR, &[]));
    }

    #[test]
    fn a_sid_adsrs_steps_show_the_milliseconds_the_chip_takes() {
        use super::super::{ATTACK_MILLISECONDS, FALL_MILLISECONDS};
        let (first, ninth) = (0, 9);
        let (quickest_attack, ninth_fall) = (2, 750);
        assert_eq!(ATTACK_MILLISECONDS[first], quickest_attack);
        assert_eq!(FALL_MILLISECONDS[ninth], ninth_fall, "a decay takes three times an attack");
    }

    #[test]
    fn a_sid_adsrs_release_refuses_a_step_past_the_chips_table() {
        let mut adsr = SidAdsrEnvelope::from_data(&part_of(spec::SID_ADSR, &[]));
        let (slowest, past_it) = (15, 16);
        assert!(adsr.set_release(Some(slowest)).is_ok());
        assert!(adsr.set_release(Some(past_it)).is_err());
        assert_eq!(adsr.release(), slowest);
    }
}
