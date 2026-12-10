// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Bitcrush's settings as an object: its Bits, Dither and Rate, and its block's Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;

use super::{constants, BITCRUSH, BITS, DITHER, RATE};
use crate::effects::{effect_tab, MIX};
use crate::settings::{part_data, Flag, Whole, Written};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BitcrushEffect {
    bits: Whole,
    dither: Flag,
    rate: Whole,
    mix: Whole,
}

impl BitcrushEffect {
    /// The bits it keeps, from 1 to 16.
    pub fn bits(&self) -> i64 {
        self.bits.played()
    }

    pub fn set_bits(&mut self, bits: Option<i64>) -> Result<(), Refusal> {
        self.bits.set(bits)
    }

    /// Whether triangular noise softens its steps.
    pub fn dither(&self) -> bool {
        self.dither.played()
    }

    pub fn set_dither(&mut self, dither: Option<bool>) {
        self.dither.set(dither);
    }

    /// The sample rate it holds a sound to, in hertz; 0 leaves the rate as it is.
    pub fn rate(&self) -> i64 {
        self.rate.played()
    }

    pub fn set_rate(&mut self, hertz: Option<i64>) -> Result<(), Refusal> {
        self.rate.set(hertz)
    }

    /// How much of it is mixed in, in percent.
    pub fn mix(&self) -> i64 {
        self.mix.played()
    }

    pub fn set_mix(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.mix.set(percent)
    }
}

impl Edited for BitcrushEffect {
    fn from_data(data: &Data) -> BitcrushEffect {
        BitcrushEffect {
            bits: Whole::read(&BITS, data),
            dither: Flag::read(&DITHER, data),
            rate: Whole::read(&RATE, data),
            mix: Whole::read_in(&BITCRUSH, &MIX, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.bits.write(&mut written);
        self.dither.write(&mut written);
        self.rate.write(&mut written);
        self.mix.write(&mut written);
        part_data(constants::NAME, written)
    }

    fn tabs(&self) -> Vec<Tab<BitcrushEffect, ()>> {
        effect_tab(vec![
            self.bits.row(|o: &BitcrushEffect| &o.bits, |o, v| o.set_bits(v)),
            self.dither.row(|o: &BitcrushEffect| &o.dither, |o, v| o.set_dither(v)),
            self.rate.row(|o: &BitcrushEffect| &o.rate, |o, v| o.set_rate(v)),
            self.mix.row(|o: &BitcrushEffect| &o.mix, |o, v| o.set_mix(v)),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn bitcrushs_settings_come_back_from_their_data_with_defaults_left_out() {
        let (few, low_rate) = (4, 8000);
        let set = part_of(
            constants::NAME,
            &[
                (constants::BITS, Data::whole(few)),
                (crate::constants::spec::RATE, Data::whole(low_rate)),
            ],
        );
        a_round_trip_keeps_what_is_set::<BitcrushEffect>(&set);
        let starting = BitcrushEffect::from_data(&part_of(constants::NAME, &[]));
        assert_eq!(starting.to_data(), part_of(constants::NAME, &[]));
    }

    #[test]
    fn bitcrush_refuses_a_rate_it_does_not_offer() {
        let mut crush = BitcrushEffect::from_data(&part_of(constants::NAME, &[]));
        let (offered, not_offered) = (11025, 11000);
        assert!(crush.set_rate(Some(offered)).is_ok());
        assert!(crush.set_rate(Some(not_offered)).is_err());
        assert_eq!(crush.rate(), offered);
    }
}
