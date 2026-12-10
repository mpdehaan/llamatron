// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Multimode's settings as an object: the filters' shared settings and its Mode.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;
use llamatron_core::editing::word::Word;

use super::MODE;
use crate::constants::spec;
use crate::settings::{part_data, Chosen, Written};
use crate::synth::filters::common::FilterCommon;
use crate::synth::filters::{
    filter_tab, FilterBuild, FilterKind, FilterMode, FilterPart, OwnSettings, EVEN_PUSH,
};

impl Word for FilterMode {
    const ALL: &'static [FilterMode] =
        &[FilterMode::Band, FilterMode::High, FilterMode::Low, FilterMode::Notch];
    const WORDS: &'static [&'static str] = &[spec::BAND, spec::HIGH, spec::LOW, spec::NOTCH];
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MultimodeFilter {
    common: FilterCommon,
    mode: Chosen<FilterMode>,
}

impl MultimodeFilter {
    pub fn common(&self) -> &FilterCommon {
        &self.common
    }

    /// What it passes: the lows, a band, the highs, or all but a notch.
    pub fn mode(&self) -> FilterMode {
        self.mode.played()
    }

    pub fn set_mode(&mut self, mode: Option<FilterMode>) -> Result<(), Refusal> {
        self.mode.set(mode)
    }

    /// The filter as the voice plays it, at a sample rate.
    pub fn compiled(&self, rate: f64) -> FilterPart {
        let common = self.common.compiled();
        let own = OwnSettings::of(&common);
        let (kind, mode, push) = (FilterKind::Multimode, self.mode(), EVEN_PUSH);
        FilterPart::of(FilterBuild { kind, mode, push, common, own, rate })
    }
}

impl Edited for MultimodeFilter {
    fn from_data(data: &Data) -> MultimodeFilter {
        MultimodeFilter { common: FilterCommon::read(data), mode: Chosen::read(&MODE, data) }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.common.cutoff.write(&mut written);
        self.common.resonance.write(&mut written);
        self.mode.write(&mut written);
        self.common.env_amount.write(&mut written);
        self.common.key_track.write(&mut written);
        self.common.drive.write(&mut written);
        part_data(spec::MULTIMODE, written)
    }

    fn tabs(&self) -> Vec<Tab<MultimodeFilter, ()>> {
        let common = &self.common;
        filter_tab(vec![
            common
                .cutoff
                .row(|o: &MultimodeFilter| &o.common.cutoff, |o, v| o.common.set_cutoff(v)),
            common
                .resonance
                .row(|o: &MultimodeFilter| &o.common.resonance, |o, v| o.common.set_resonance(v)),
            self.mode.row(|o: &MultimodeFilter| &o.mode, |o, v| o.set_mode(v)),
            common
                .env_amount
                .row(|o: &MultimodeFilter| &o.common.env_amount, |o, v| o.common.set_env_amount(v)),
            common
                .key_track
                .row(|o: &MultimodeFilter| &o.common.key_track, |o, v| o.common.set_key_track(v)),
            common.drive.row(|o: &MultimodeFilter| &o.common.drive, |o, v| o.common.set_drive(v)),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn a_multimodes_settings_come_back_from_their_data_with_defaults_left_out() {
        let set = part_of(spec::MULTIMODE, &[(spec::MODE, Data::text(spec::NOTCH))]);
        a_round_trip_keeps_what_is_set::<MultimodeFilter>(&set);
        let starting = MultimodeFilter::from_data(&part_of(spec::MULTIMODE, &[]));
        assert_eq!(starting.to_data(), part_of(spec::MULTIMODE, &[]));
    }

    #[test]
    fn a_multimodes_resonance_refuses_more_than_full() {
        let mut multimode = MultimodeFilter::from_data(&part_of(spec::MULTIMODE, &[]));
        let (full, past_it) = (100, 101);
        assert!(multimode.common.set_resonance(Some(full)).is_ok());
        assert!(multimode.common.set_resonance(Some(past_it)).is_err());
        assert_eq!(multimode.common().resonance(), full);
    }
}
