// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drive's settings as an object: its Curve and Amount, and its block's Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;
use llamatron_core::editing::word::Word;

use super::{Curve, Drive, AMOUNT, CURVE, DRIVE};
use crate::constants::spec;
use crate::effects::{effect_tab, MIX};
use crate::settings::{part_data, Chosen, Whole, Written};

impl Word for Curve {
    const ALL: &'static [Curve] =
        &[Curve::Soft, Curve::Warm, Curve::Hard, Curve::Fold, Curve::Wrap];
    const WORDS: &'static [&'static str] =
        &[spec::SOFT, spec::WARM, spec::HARD, spec::FOLD, spec::WRAP];
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DriveEffect {
    curve: Chosen<Curve>,
    amount: Whole,
    mix: Whole,
}

impl DriveEffect {
    pub fn curve(&self) -> Curve {
        self.curve.played()
    }

    pub fn set_curve(&mut self, curve: Option<Curve>) -> Result<(), Refusal> {
        self.curve.set(curve)
    }

    /// How hard it pushes the sound into its curve, in percent.
    pub fn amount(&self) -> i64 {
        self.amount.played()
    }

    pub fn set_amount(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.amount.set(percent)
    }

    /// How much of it is mixed in, in percent.
    pub fn mix(&self) -> i64 {
        self.mix.played()
    }

    pub fn set_mix(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.mix.set(percent)
    }

    /// The effect as its block plays it.
    pub fn compiled(&self) -> Drive {
        Drive::new(self.curve(), self.amount.as_read())
    }
}

impl Edited for DriveEffect {
    fn from_data(data: &Data) -> DriveEffect {
        DriveEffect {
            curve: Chosen::read(&CURVE, data),
            amount: Whole::read(&AMOUNT, data),
            mix: Whole::read_in(&DRIVE, &MIX, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.curve.write(&mut written);
        self.amount.write(&mut written);
        self.mix.write(&mut written);
        part_data(spec::DRIVE_EFFECT, written)
    }

    fn tabs(&self) -> Vec<Tab<DriveEffect, ()>> {
        effect_tab(vec![
            self.curve.row(|o: &DriveEffect| &o.curve, |o, v| o.set_curve(v)),
            self.amount.row(|o: &DriveEffect| &o.amount, |o, v| o.set_amount(v)),
            self.mix.row(|o: &DriveEffect| &o.mix, |o, v| o.set_mix(v)),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn drives_settings_come_back_from_their_data_with_defaults_left_out() {
        let hard = 90;
        let set = part_of(
            spec::DRIVE_EFFECT,
            &[(spec::CURVE, Data::text(spec::FOLD)), (spec::AMOUNT, Data::whole(hard))],
        );
        a_round_trip_keeps_what_is_set::<DriveEffect>(&set);
        let starting = DriveEffect::from_data(&part_of(spec::DRIVE_EFFECT, &[]));
        assert_eq!(starting.to_data(), part_of(spec::DRIVE_EFFECT, &[]));
    }

    #[test]
    fn drives_amount_refuses_more_than_full() {
        let mut drive = DriveEffect::from_data(&part_of(spec::DRIVE_EFFECT, &[]));
        let (full, past_it) = (100, 101);
        assert!(drive.set_amount(Some(full)).is_ok());
        assert!(drive.set_amount(Some(past_it)).is_err());
        assert_eq!(drive.amount(), full);
    }
}
