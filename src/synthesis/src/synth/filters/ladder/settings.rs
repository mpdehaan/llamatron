// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Ladder's settings as an object: the filters' shared settings, its Slope and its Bass compensation.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;

use super::{BASS_COMPENSATION, SLOPE};
use crate::constants::spec;
use crate::dsp::four_stages::STAGES;
use crate::settings::{part_data, Whole, Written};
use crate::synth::filters::common::{share, FilterCommon};
use crate::synth::filters::{
    filter_tab, FilterBuild, FilterKind, FilterMode, FilterPart, OwnSettings, EVEN_PUSH,
};

/// How steep a pole of the Ladder is, in decibels an octave.
const DB_A_POLE: i64 = 6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LadderFilter {
    common: FilterCommon,
    slope: Whole,
    bass_compensation: Whole,
}

impl LadderFilter {
    pub fn common(&self) -> &FilterCommon {
        &self.common
    }

    /// Its slope, in decibels an octave: 6 for each pole it runs.
    pub fn slope(&self) -> i64 {
        self.slope.played()
    }

    pub fn set_slope(&mut self, decibels: Option<i64>) -> Result<(), Refusal> {
        self.slope.set(decibels)
    }

    /// How much of the bass its Resonance thins it gives back, in percent.
    pub fn bass_compensation(&self) -> i64 {
        self.bass_compensation.played()
    }

    pub fn set_bass_compensation(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.bass_compensation.set(percent)
    }

    /// The filter as the voice plays it, at a sample rate: as many poles as its slope runs, and the bass it gives back.
    pub fn compiled(&self, rate: f64) -> FilterPart {
        let common = self.common.compiled();
        let poles = (self.slope() / DB_A_POLE).clamp(1, STAGES as i64) as usize;
        let own = OwnSettings {
            poles,
            bass_compensation: share(self.bass_compensation()),
            ..OwnSettings::of(&common)
        };
        let (kind, mode, push) = (FilterKind::Ladder, FilterMode::Low, EVEN_PUSH);
        FilterPart::of(FilterBuild { kind, mode, push, common, own, rate })
    }
}

impl Edited for LadderFilter {
    fn from_data(data: &Data) -> LadderFilter {
        LadderFilter {
            common: FilterCommon::read(data),
            slope: Whole::read(&SLOPE, data),
            bass_compensation: Whole::read(&BASS_COMPENSATION, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.common.cutoff.write(&mut written);
        self.common.resonance.write(&mut written);
        self.slope.write(&mut written);
        self.common.env_amount.write(&mut written);
        self.common.key_track.write(&mut written);
        self.common.drive.write(&mut written);
        self.bass_compensation.write(&mut written);
        part_data(spec::LADDER, written)
    }

    fn tabs(&self) -> Vec<Tab<LadderFilter, ()>> {
        let common = &self.common;
        filter_tab(vec![
            common.cutoff.row(|o: &LadderFilter| &o.common.cutoff, |o, v| o.common.set_cutoff(v)),
            common
                .resonance
                .row(|o: &LadderFilter| &o.common.resonance, |o, v| o.common.set_resonance(v)),
            self.slope.row(|o: &LadderFilter| &o.slope, |o, v| o.set_slope(v)),
            common
                .env_amount
                .row(|o: &LadderFilter| &o.common.env_amount, |o, v| o.common.set_env_amount(v)),
            common
                .key_track
                .row(|o: &LadderFilter| &o.common.key_track, |o, v| o.common.set_key_track(v)),
            common.drive.row(|o: &LadderFilter| &o.common.drive, |o, v| o.common.set_drive(v)),
            self.bass_compensation
                .row(|o: &LadderFilter| &o.bass_compensation, |o, v| o.set_bass_compensation(v)),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn a_ladders_settings_come_back_from_their_data_with_defaults_left_out() {
        let (bright, twelve_db) = (4000, 12);
        let set = part_of(
            spec::LADDER,
            &[(spec::CUTOFF, Data::whole(bright)), (spec::SLOPE, Data::whole(twelve_db))],
        );
        a_round_trip_keeps_what_is_set::<LadderFilter>(&set);
        let starting = LadderFilter::from_data(&part_of(spec::LADDER, &[]));
        assert_eq!(starting.to_data(), part_of(spec::LADDER, &[]));
    }

    #[test]
    fn a_ladders_slope_refuses_a_slope_it_does_not_offer() {
        let mut ladder = LadderFilter::from_data(&part_of(spec::LADDER, &[]));
        let (offered, not_offered) = (18, 20);
        assert!(ladder.set_slope(Some(offered)).is_ok());
        assert!(ladder.set_slope(Some(not_offered)).is_err());
        assert_eq!(ladder.slope(), offered);
    }
}
