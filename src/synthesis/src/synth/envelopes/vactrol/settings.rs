// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Vactrol's settings as an object: its Trigger and a flash's length, and its cell's Response, Memory, Age and
//! Stability.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::shown::Shown;
use llamatron_core::editing::tab::Tab;

use super::{vactrol, VactrolCell, AGE, MEMORY, RESPONSE, STABILITY, TRIGGER, TRIGGER_TIME};
use crate::constants::spec;
use crate::settings::{part_data, Chosen, Whole, Written};
use crate::synth::envelopes::{envelope_tab, EnvelopePart};
use crate::synth::photocell::Lit;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VactrolEnvelope {
    trigger: Chosen<Lit>,
    trigger_time: Whole,
    response: Whole,
    memory: Whole,
    age: Whole,
    stability: Whole,
}

impl VactrolEnvelope {
    /// How its cell is lit: by a flash, or while the key is held.
    pub fn trigger(&self) -> Lit {
        self.trigger.played()
    }

    pub fn set_trigger(&mut self, lit: Option<Lit>) -> Result<(), Refusal> {
        self.trigger.set(lit)
    }

    /// A flash's length, in tenths of a millisecond.
    pub fn trigger_time(&self) -> i64 {
        self.trigger_time.played()
    }

    pub fn set_trigger_time(&mut self, tenths: Option<i64>) -> Result<(), Refusal> {
        self.trigger_time.set(tenths)
    }

    /// How lazy its cell is, in percent, from fast to lazy.
    pub fn response(&self) -> i64 {
        self.response.played()
    }

    pub fn set_response(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.response.set(percent)
    }

    /// How much its cell remembers being lit, in percent.
    pub fn memory(&self) -> i64 {
        self.memory.played()
    }

    pub fn set_memory(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.memory.set(percent)
    }

    /// How worn its cell is, in percent.
    pub fn age(&self) -> i64 {
        self.age.played()
    }

    pub fn set_age(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.age.set(percent)
    }

    /// How steady its cell is from note to note, in percent.
    pub fn stability(&self) -> i64 {
        self.stability.played()
    }

    pub fn set_stability(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.stability.set(percent)
    }

    /// The envelope as the voice plays it.
    pub fn compiled(&self) -> EnvelopePart {
        vactrol(VactrolCell {
            response: self.response.as_read(),
            age: self.age.as_read(),
            stability: self.stability.as_read(),
            memory: self.memory.as_read(),
            lit: self.trigger(),
            flash: self.trigger_time.as_read(),
        })
    }
}

impl Edited for VactrolEnvelope {
    fn from_data(data: &Data) -> VactrolEnvelope {
        VactrolEnvelope {
            trigger: Chosen::read(&TRIGGER, data),
            trigger_time: Whole::read(&TRIGGER_TIME, data),
            response: Whole::read(&RESPONSE, data),
            memory: Whole::read(&MEMORY, data),
            age: Whole::read(&AGE, data),
            stability: Whole::read(&STABILITY, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.trigger.write(&mut written);
        for setting in [self.trigger_time, self.response, self.memory, self.age, self.stability] {
            setting.write(&mut written);
        }
        part_data(spec::VACTROL, written)
    }

    fn tabs(&self) -> Vec<Tab<VactrolEnvelope, ()>> {
        let mut trigger_time = self
            .trigger_time
            .row(|o: &VactrolEnvelope| &o.trigger_time, |o, v| o.set_trigger_time(v));
        // A flash's length acts only while a flash lights the cell.
        trigger_time.shown = Shown::when(|o: &VactrolEnvelope| o.trigger() == Lit::ByFlash);
        envelope_tab(vec![
            self.trigger.row(|o: &VactrolEnvelope| &o.trigger, |o, v| o.set_trigger(v)),
            trigger_time,
            self.response.row(|o: &VactrolEnvelope| &o.response, |o, v| o.set_response(v)),
            self.memory.row(|o: &VactrolEnvelope| &o.memory, |o, v| o.set_memory(v)),
            self.age.row(|o: &VactrolEnvelope| &o.age, |o, v| o.set_age(v)),
            self.stability.row(|o: &VactrolEnvelope| &o.stability, |o, v| o.set_stability(v)),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn a_vactrols_settings_come_back_from_their_data_with_defaults_left_out() {
        let fast = 10;
        let set = part_of(
            spec::VACTROL,
            &[(spec::TRIGGER, Data::text(spec::GATE)), (spec::RESPONSE, Data::whole(fast))],
        );
        a_round_trip_keeps_what_is_set::<VactrolEnvelope>(&set);
        let starting = VactrolEnvelope::from_data(&part_of(spec::VACTROL, &[]));
        assert_eq!(starting.to_data(), part_of(spec::VACTROL, &[]));
    }

    #[test]
    fn a_vactrols_trigger_time_refuses_a_flash_past_its_longest() {
        let mut cell = VactrolEnvelope::from_data(&part_of(spec::VACTROL, &[]));
        let (longest, past_it) = (500, 501);
        assert!(cell.set_trigger_time(Some(longest)).is_ok());
        assert!(cell.set_trigger_time(Some(past_it)).is_err());
        assert_eq!(cell.trigger_time(), longest);
    }
}
