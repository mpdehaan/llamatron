// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The SID's settings as an object: its Wave, Pulse width, Ring and Sync, the Interval of its second oscillator, its
//! Arpeggio, and its Detune and Fine.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;
use llamatron_core::editing::word::ClosedSet;

use super::arpeggio::Arpeggio;
use super::{INTERVAL, PULSE_WIDTH, RING_ON, SYNC_ON, WAVE};
use crate::constants::spec;
use crate::settings::{part_data, Chosen, Flag, Whole, Written};
use crate::synth::oscillators::detuning::Detuning;
use crate::synth::oscillators::{
    column, oscillators_tab, OscillatorPart, OscillatorSettings, SidWave,
};

impl ClosedSet for SidWave {
    const ALL: &'static [SidWave] =
        &[SidWave::Triangle, SidWave::Saw, SidWave::Pulse, SidWave::Noise];
    const WORDS: &'static [&'static str] = &[spec::TRIANGLE, spec::SAW, spec::PULSE, spec::NOISE];
}

#[derive(Clone, Debug, PartialEq)]
pub struct SidSettings {
    wave: Chosen<SidWave>,
    pulse_width: Whole,
    ring: Flag,
    sync: Flag,
    interval: Whole,
    arpeggio: Arpeggio,
    detuning: Detuning,
}

impl SidSettings {
    pub fn wave(&self) -> SidWave {
        self.wave.played()
    }

    pub fn set_wave(&mut self, wave: Option<SidWave>) -> Result<(), Refusal> {
        self.wave.set(wave)
    }

    /// The pulse's width, in percent of a cycle.
    pub fn pulse_width(&self) -> i64 {
        self.pulse_width.played()
    }

    pub fn set_pulse_width(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.pulse_width.set(percent)
    }

    pub fn is_ring_on(&self) -> bool {
        self.ring.played()
    }

    pub fn set_ring_on(&mut self, on: Option<bool>) {
        self.ring.set(on);
    }

    pub fn is_sync_on(&self) -> bool {
        self.sync.played()
    }

    pub fn set_sync_on(&mut self, on: Option<bool>) {
        self.sync.set(on);
    }

    /// The half steps the second oscillator stands from the first.
    pub fn interval(&self) -> i64 {
        self.interval.played()
    }

    pub fn set_interval(&mut self, half_steps: Option<i64>) -> Result<(), Refusal> {
        self.interval.set(half_steps)
    }

    pub fn arpeggio(&self) -> &[i64] {
        self.arpeggio.steps()
    }

    pub fn set_arpeggio(&mut self, steps: Option<Vec<i64>>) -> Result<(), Refusal> {
        self.arpeggio.set(steps)
    }

    pub fn detuning(&self) -> &Detuning {
        &self.detuning
    }

    pub fn detuning_mut(&mut self) -> &mut Detuning {
        &mut self.detuning
    }
}

impl SavedObject for SidSettings {
    fn from_data(data: &Data) -> SidSettings {
        SidSettings {
            wave: Chosen::read(&WAVE, data),
            pulse_width: Whole::read(&PULSE_WIDTH, data),
            ring: Flag::read(&RING_ON, data),
            sync: Flag::read(&SYNC_ON, data),
            interval: Whole::read(&INTERVAL, data),
            arpeggio: Arpeggio::read(data),
            detuning: Detuning::read(data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.wave.write(&mut written);
        self.pulse_width.write(&mut written);
        self.ring.write(&mut written);
        self.sync.write(&mut written);
        self.interval.write(&mut written);
        self.arpeggio.write(&mut written);
        self.detuning.write(&mut written);
        part_data(spec::SID, written)
    }

    fn tabs(&self) -> Vec<Tab<SidSettings, ()>> {
        let mut rows = vec![
            self.wave.row(|sid: &SidSettings| &sid.wave, SidSettings::set_wave),
            self.pulse_width
                .row(|sid: &SidSettings| &sid.pulse_width, SidSettings::set_pulse_width),
            self.ring.row(|sid: &SidSettings| &sid.ring, SidSettings::set_ring_on),
            self.sync.row(|sid: &SidSettings| &sid.sync, SidSettings::set_sync_on),
            self.interval.row(|sid: &SidSettings| &sid.interval, SidSettings::set_interval),
            Arpeggio::row(|sid: &SidSettings| &sid.arpeggio, SidSettings::set_arpeggio),
        ];
        rows.extend(self.detuning.rows(SidSettings::detuning, SidSettings::detuning_mut));
        oscillators_tab(vec![column(None, rows)])
    }
}

impl OscillatorSettings for SidSettings {
    fn compiled(&self, rate: f64) -> OscillatorPart {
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
    fn the_sids_settings_come_back_from_their_data_with_defaults_left_out() {
        let (narrow, an_octave, a_fifth) = (20, 12, 7);
        let steps = Data::List(vec![Data::whole(0), Data::whole(an_octave)]);
        let synced = part_of(
            spec::SID,
            &[
                (spec::WAVE, Data::text(spec::SAW)),
                (spec::PULSE_WIDTH, Data::whole(narrow)),
                (spec::SYNC_ON, Data::Bool(true)),
                (spec::ARPEGGIO, steps),
            ],
        );
        a_round_trip_keeps_what_is_set::<SidSettings>(&synced);
        let defaults = part_of(
            spec::SID,
            &[(spec::INTERVAL, Data::whole(a_fifth)), (spec::RING_ON, Data::Bool(false))],
        );
        assert_eq!(SidSettings::from_data(&defaults).to_data(), part_of(spec::SID, &[]));
    }

    #[test]
    fn the_sids_interval_and_arpeggio_refuse_what_is_past_their_limits() {
        let mut sid = SidSettings::from_data(&part_of(spec::SID, &[]));
        let past_two_octaves = 25;
        assert!(sid.set_interval(Some(past_two_octaves)).is_err());
        assert!(sid.set_arpeggio(Some(vec![0, past_two_octaves])).is_err());
        let too_many = vec![0; super::super::arpeggio::MOST_STEPS as usize + 1];
        assert!(sid.set_arpeggio(Some(too_many)).is_err());
        assert!(sid.arpeggio().is_empty());
    }
}
