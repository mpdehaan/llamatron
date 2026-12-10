// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Cut Filter's settings as an object: its low cut's and its high cut's frequency and slope. It is heard whole, so
//! it has no Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;

use super::{constants, text, HIGH_FREQ, HIGH_SLOPE, LOW_FREQ, LOW_SLOPE};
use crate::effects::effect_columns_tab;
use crate::settings::{part_data, Whole, Written};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CutFilterEffect {
    low_freq: Whole,
    low_slope: Whole,
    high_freq: Whole,
    high_slope: Whole,
}

impl CutFilterEffect {
    /// Where the low cut takes away what is under it, in hertz; 0 for off.
    pub fn low_freq(&self) -> i64 {
        self.low_freq.played()
    }

    pub fn set_low_freq(&mut self, hertz: Option<i64>) -> Result<(), Refusal> {
        self.low_freq.set(hertz)
    }

    /// The low cut's slope, in decibels an octave.
    pub fn low_slope(&self) -> i64 {
        self.low_slope.played()
    }

    pub fn set_low_slope(&mut self, decibels: Option<i64>) -> Result<(), Refusal> {
        self.low_slope.set(decibels)
    }

    /// Where the high cut takes away what is over it, in hertz; 0 for off.
    pub fn high_freq(&self) -> i64 {
        self.high_freq.played()
    }

    pub fn set_high_freq(&mut self, hertz: Option<i64>) -> Result<(), Refusal> {
        self.high_freq.set(hertz)
    }

    /// The high cut's slope, in decibels an octave.
    pub fn high_slope(&self) -> i64 {
        self.high_slope.played()
    }

    pub fn set_high_slope(&mut self, decibels: Option<i64>) -> Result<(), Refusal> {
        self.high_slope.set(decibels)
    }
}

impl Edited for CutFilterEffect {
    fn from_data(data: &Data) -> CutFilterEffect {
        CutFilterEffect {
            low_freq: Whole::read(&LOW_FREQ, data),
            low_slope: Whole::read(&LOW_SLOPE, data),
            high_freq: Whole::read(&HIGH_FREQ, data),
            high_slope: Whole::read(&HIGH_SLOPE, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        for setting in [self.low_freq, self.low_slope, self.high_freq, self.high_slope] {
            setting.write(&mut written);
        }
        part_data(constants::NAME, written)
    }

    fn tabs(&self) -> Vec<Tab<CutFilterEffect, ()>> {
        effect_columns_tab(vec![
            (
                Some(text::MSG_LOW_HEADING),
                vec![
                    self.low_freq.row(|o: &CutFilterEffect| &o.low_freq, |o, v| o.set_low_freq(v)),
                    self.low_slope
                        .row(|o: &CutFilterEffect| &o.low_slope, |o, v| o.set_low_slope(v)),
                ],
            ),
            (
                Some(text::MSG_HIGH_HEADING),
                vec![
                    self.high_freq
                        .row(|o: &CutFilterEffect| &o.high_freq, |o, v| o.set_high_freq(v)),
                    self.high_slope
                        .row(|o: &CutFilterEffect| &o.high_slope, |o, v| o.set_high_slope(v)),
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
    fn a_cut_filters_settings_come_back_from_their_data_with_defaults_left_out() {
        let (off, steep) = (0, 24);
        let set = part_of(
            constants::NAME,
            &[(constants::LOW_FREQ, Data::whole(off)), (constants::HIGH_SLOPE, Data::whole(steep))],
        );
        a_round_trip_keeps_what_is_set::<CutFilterEffect>(&set);
        let starting = CutFilterEffect::from_data(&part_of(constants::NAME, &[]));
        assert_eq!(starting.to_data(), part_of(constants::NAME, &[]));
    }

    #[test]
    fn a_cut_filters_slope_refuses_a_slope_it_does_not_offer() {
        let mut cut = CutFilterEffect::from_data(&part_of(constants::NAME, &[]));
        let (offered, not_offered) = (12, 18);
        assert!(cut.set_low_slope(Some(offered)).is_ok());
        assert!(cut.set_low_slope(Some(not_offered)).is_err());
        assert_eq!(cut.low_slope(), offered);
    }
}
