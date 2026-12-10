// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Tilt EQ's settings as an object: its Tilt and its Pivot. It is heard whole, so it has no Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;

use super::{constants, PIVOT, TILT};
use crate::effects::effect_tab;
use crate::settings::{part_data, Whole, Written};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TiltEqEffect {
    tilt: Whole,
    pivot: Whole,
}

impl TiltEqEffect {
    /// How far it tips the treble up and the bass down, in half decibels; below 0 the other way round.
    pub fn tilt(&self) -> i64 {
        self.tilt.played()
    }

    pub fn set_tilt(&mut self, half_decibels: Option<i64>) -> Result<(), Refusal> {
        self.tilt.set(half_decibels)
    }

    /// The frequency it tips around, in hertz.
    pub fn pivot(&self) -> i64 {
        self.pivot.played()
    }

    pub fn set_pivot(&mut self, hertz: Option<i64>) -> Result<(), Refusal> {
        self.pivot.set(hertz)
    }
}

impl Edited for TiltEqEffect {
    fn from_data(data: &Data) -> TiltEqEffect {
        TiltEqEffect { tilt: Whole::read(&TILT, data), pivot: Whole::read(&PIVOT, data) }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.tilt.write(&mut written);
        self.pivot.write(&mut written);
        part_data(constants::NAME, written)
    }

    fn tabs(&self) -> Vec<Tab<TiltEqEffect, ()>> {
        effect_tab(vec![
            self.tilt.row(|o: &TiltEqEffect| &o.tilt, |o, v| o.set_tilt(v)),
            self.pivot.row(|o: &TiltEqEffect| &o.pivot, |o, v| o.set_pivot(v)),
        ])
    }
}

#[cfg(test)]
mod settings_tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn a_tilt_eqs_settings_come_back_from_their_data_with_defaults_left_out() {
        let (bright, low_pivot) = (6, 250);
        let set = part_of(
            constants::NAME,
            &[(constants::TILT, Data::whole(bright)), (constants::PIVOT, Data::whole(low_pivot))],
        );
        a_round_trip_keeps_what_is_set::<TiltEqEffect>(&set);
        let starting = TiltEqEffect::from_data(&part_of(constants::NAME, &[]));
        assert_eq!(starting.to_data(), part_of(constants::NAME, &[]));
    }

    #[test]
    fn a_tilt_eqs_pivot_refuses_a_frequency_it_does_not_offer() {
        let mut eq = TiltEqEffect::from_data(&part_of(constants::NAME, &[]));
        let (offered, not_offered) = (2000, 1500);
        assert!(eq.set_pivot(Some(offered)).is_ok());
        assert!(eq.set_pivot(Some(not_offered)).is_err());
        assert_eq!(eq.pivot(), offered);
    }
}
