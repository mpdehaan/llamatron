// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Shelf EQ's settings as an object: its low and its high shelf, each a frequency, a gain and a slope. It is heard
//! whole, so it has no Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::row::Row;
use llamatron_core::editing::tab::Tab;

use super::{constants, text, HIGH_FREQ, HIGH_GAIN, HIGH_SLOPE, LOW_FREQ, LOW_GAIN, LOW_SLOPE};
use crate::effects::effect_columns_tab;
use crate::settings::{part_data, Whole, Written};
use crate::Setting;

/// One shelf: where it starts, in hertz, how far it lifts or cuts, in half decibels, and its slope, in decibels an
/// octave.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShelfBand {
    frequency: Whole,
    gain: Whole,
    slope: Whole,
}

/// How many settings a shelf has: its frequency, gain and slope.
const SETTINGS_A_SHELF: usize = 3;

impl ShelfBand {
    fn read(settings: [&'static Setting; SETTINGS_A_SHELF], data: &Data) -> ShelfBand {
        let [frequency, gain, slope] = settings;
        ShelfBand {
            frequency: Whole::read(frequency, data),
            gain: Whole::read(gain, data),
            slope: Whole::read(slope, data),
        }
    }

    pub fn frequency(&self) -> i64 {
        self.frequency.played()
    }

    pub fn set_frequency(&mut self, hertz: Option<i64>) -> Result<(), Refusal> {
        self.frequency.set(hertz)
    }

    pub fn gain(&self) -> i64 {
        self.gain.played()
    }

    pub fn set_gain(&mut self, half_decibels: Option<i64>) -> Result<(), Refusal> {
        self.gain.set(half_decibels)
    }

    pub fn slope(&self) -> i64 {
        self.slope.played()
    }

    pub fn set_slope(&mut self, decibels: Option<i64>) -> Result<(), Refusal> {
        self.slope.set(decibels)
    }

    fn write(&self, written: &mut Written) {
        for setting in [self.frequency, self.gain, self.slope] {
            setting.write(written);
        }
    }
}

/// Which of the Shelf EQ's shelves a row edits.
#[derive(Clone, Copy)]
enum Shelf {
    Low,
    High,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShelfEqEffect {
    low: ShelfBand,
    high: ShelfBand,
}

impl ShelfEqEffect {
    pub fn low(&self) -> &ShelfBand {
        &self.low
    }

    pub fn high(&self) -> &ShelfBand {
        &self.high
    }

    fn band(&self, shelf: Shelf) -> &ShelfBand {
        match shelf {
            Shelf::Low => &self.low,
            Shelf::High => &self.high,
        }
    }

    fn band_mut(&mut self, shelf: Shelf) -> &mut ShelfBand {
        match shelf {
            Shelf::Low => &mut self.low,
            Shelf::High => &mut self.high,
        }
    }
}

/// A shelf's rows, written once for both shelves.
fn band_rows(effect: &ShelfEqEffect, shelf: Shelf) -> Vec<Row<ShelfEqEffect, ()>> {
    let band = effect.band(shelf);
    vec![
        band.frequency.row(
            move |o: &ShelfEqEffect| &o.band(shelf).frequency,
            move |o, v| o.band_mut(shelf).set_frequency(v),
        ),
        band.gain.row(
            move |o: &ShelfEqEffect| &o.band(shelf).gain,
            move |o, v| o.band_mut(shelf).set_gain(v),
        ),
        band.slope.row(
            move |o: &ShelfEqEffect| &o.band(shelf).slope,
            move |o, v| o.band_mut(shelf).set_slope(v),
        ),
    ]
}

impl Edited for ShelfEqEffect {
    fn from_data(data: &Data) -> ShelfEqEffect {
        ShelfEqEffect {
            low: ShelfBand::read([&LOW_FREQ, &LOW_GAIN, &LOW_SLOPE], data),
            high: ShelfBand::read([&HIGH_FREQ, &HIGH_GAIN, &HIGH_SLOPE], data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.low.write(&mut written);
        self.high.write(&mut written);
        part_data(constants::NAME, written)
    }

    fn tabs(&self) -> Vec<Tab<ShelfEqEffect, ()>> {
        effect_columns_tab(vec![
            (Some(text::MSG_LOW_HEADING), band_rows(self, Shelf::Low)),
            (Some(text::MSG_HIGH_HEADING), band_rows(self, Shelf::High)),
        ])
    }
}

#[cfg(test)]
mod settings_tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn a_shelf_eqs_settings_come_back_from_their_data_with_defaults_left_out() {
        let (lifted, firm) = (8, 12);
        let set = part_of(
            constants::NAME,
            &[
                (constants::LOW_GAIN, Data::whole(lifted)),
                (constants::HIGH_SLOPE, Data::whole(firm)),
            ],
        );
        a_round_trip_keeps_what_is_set::<ShelfEqEffect>(&set);
        let starting = ShelfEqEffect::from_data(&part_of(constants::NAME, &[]));
        assert_eq!(starting.to_data(), part_of(constants::NAME, &[]));
    }

    #[test]
    fn a_shelfs_gain_refuses_more_than_fifteen_decibels() {
        let mut eq = ShelfEqEffect::from_data(&part_of(constants::NAME, &[]));
        let (most, past_it) = (30, 31);
        assert!(eq.high.set_gain(Some(most)).is_ok());
        assert!(eq.high.set_gain(Some(past_it)).is_err());
        assert_eq!(eq.high().gain(), most);
    }
}
