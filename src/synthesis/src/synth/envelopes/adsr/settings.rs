// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The ADSR's settings as an object: its Attack and the attack's curve, Hold, Decay, Snap, Sustain and Release.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;

use super::{compiled, Shape, Stages, ATTACK, DECAY, HOLD, RELEASE, SNAP, SUSTAIN};
use crate::constants::spec;
use crate::settings::{part_data, Whole, Written};
use crate::synth::envelopes::{envelope_tab, EnvelopePart, ATTACK_CURVE};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdsrEnvelope {
    attack: Whole,
    attack_curve: Whole,
    hold: Whole,
    decay: Whole,
    snap: Whole,
    sustain: Whole,
    release: Whole,
}

impl AdsrEnvelope {
    /// Its attack, in milliseconds.
    pub fn attack(&self) -> i64 {
        self.attack.played()
    }

    pub fn set_attack(&mut self, milliseconds: Option<i64>) -> Result<(), Refusal> {
        self.attack.set(milliseconds)
    }

    /// How its attack curves, from -100 (a swell) to 100 (a punch).
    pub fn attack_curve(&self) -> i64 {
        self.attack_curve.played()
    }

    pub fn set_attack_curve(&mut self, curve: Option<i64>) -> Result<(), Refusal> {
        self.attack_curve.set(curve)
    }

    /// How long it holds full before its decay, in milliseconds.
    pub fn hold(&self) -> i64 {
        self.hold.played()
    }

    pub fn set_hold(&mut self, milliseconds: Option<i64>) -> Result<(), Refusal> {
        self.hold.set(milliseconds)
    }

    /// Its decay, in milliseconds.
    pub fn decay(&self) -> i64 {
        self.decay.played()
    }

    pub fn set_decay(&mut self, milliseconds: Option<i64>) -> Result<(), Refusal> {
        self.decay.set(milliseconds)
    }

    /// How sharply each stage starts, in percent.
    pub fn snap(&self) -> i64 {
        self.snap.played()
    }

    pub fn set_snap(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.snap.set(percent)
    }

    /// The level it sustains while the key is held, in percent.
    pub fn sustain(&self) -> i64 {
        self.sustain.played()
    }

    pub fn set_sustain(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.sustain.set(percent)
    }

    /// Its release, in milliseconds.
    pub fn release(&self) -> i64 {
        self.release.played()
    }

    pub fn set_release(&mut self, milliseconds: Option<i64>) -> Result<(), Refusal> {
        self.release.set(milliseconds)
    }

    /// The envelope as the voice plays it.
    pub fn compiled(&self) -> EnvelopePart {
        let stages = Stages {
            attack: self.attack.as_read(),
            curve: self.attack_curve.as_read(),
            hold: self.hold.as_read(),
            decay: self.decay.as_read(),
            snap: self.snap.as_read(),
            sustain: self.sustain.as_read(),
            release: self.release.as_read(),
        };
        compiled(stages, Shape::EveryStage)
    }
}

impl Edited for AdsrEnvelope {
    fn from_data(data: &Data) -> AdsrEnvelope {
        AdsrEnvelope {
            attack: Whole::read(&ATTACK, data),
            attack_curve: Whole::read(&ATTACK_CURVE, data),
            hold: Whole::read(&HOLD, data),
            decay: Whole::read(&DECAY, data),
            snap: Whole::read(&SNAP, data),
            sustain: Whole::read(&SUSTAIN, data),
            release: Whole::read(&RELEASE, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        for setting in [
            self.attack,
            self.attack_curve,
            self.hold,
            self.decay,
            self.snap,
            self.sustain,
            self.release,
        ] {
            setting.write(&mut written);
        }
        part_data(spec::ADSR, written)
    }

    fn tabs(&self) -> Vec<Tab<AdsrEnvelope, ()>> {
        envelope_tab(vec![
            self.attack.row(|o: &AdsrEnvelope| &o.attack, |o, v| o.set_attack(v)),
            self.attack_curve.row(|o: &AdsrEnvelope| &o.attack_curve, |o, v| o.set_attack_curve(v)),
            self.hold.row(|o: &AdsrEnvelope| &o.hold, |o, v| o.set_hold(v)),
            self.decay.row(|o: &AdsrEnvelope| &o.decay, |o, v| o.set_decay(v)),
            self.snap.row(|o: &AdsrEnvelope| &o.snap, |o, v| o.set_snap(v)),
            self.sustain.row(|o: &AdsrEnvelope| &o.sustain, |o, v| o.set_sustain(v)),
            self.release.row(|o: &AdsrEnvelope| &o.release, |o, v| o.set_release(v)),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn an_adsrs_settings_come_back_from_their_data_with_defaults_left_out() {
        let (slow_attack, low_sustain) = (800, 20);
        let set = part_of(
            spec::ADSR,
            &[(spec::ATTACK, Data::whole(slow_attack)), (spec::SUSTAIN, Data::whole(low_sustain))],
        );
        a_round_trip_keeps_what_is_set::<AdsrEnvelope>(&set);
        let starting = AdsrEnvelope::from_data(&part_of(spec::ADSR, &[]));
        assert_eq!(starting.to_data(), part_of(spec::ADSR, &[]));
    }

    #[test]
    fn an_adsrs_sustain_refuses_more_than_full() {
        let mut adsr = AdsrEnvelope::from_data(&part_of(spec::ADSR, &[]));
        let (full, past_it) = (100, 101);
        assert!(adsr.set_sustain(Some(full)).is_ok());
        assert!(adsr.set_sustain(Some(past_it)).is_err());
        assert_eq!(adsr.sustain(), full);
    }
}
