// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Basic's settings as an object: its list of oscillators, each one item of the same type in a column of its own.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::tab::Tab;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::oscillator::BasicOscillator;
use super::{OSCILLATORS, PLAYED};
use crate::constants::spec;
use crate::settings::part_data;
use crate::synth::oscillators::{
    column, oscillators_tab, text, OscillatorPart, OscillatorSettings,
};

#[derive(Clone, Debug, PartialEq)]
pub struct BasicSettings {
    /// The oscillators the part plays, its own or those it starts with, at least as many as it plays.
    oscillators: Vec<BasicOscillator>,
}

impl BasicSettings {
    /// The oscillators it plays, its first alone.
    pub fn played(&self) -> &[BasicOscillator] {
        &self.oscillators[..PLAYED]
    }

    /// The list as data: every oscillator, those at the end holding nothing of their own left out.
    fn list_data(&self) -> Data {
        let mut items: Vec<Data> = self.oscillators.iter().map(BasicOscillator::to_data).collect();
        while items.last().is_some_and(|item| *item == Data::map_of(Vec::new())) {
            items.pop();
        }
        Data::List(items)
    }
}

impl Edited for BasicSettings {
    fn from_data(data: &Data) -> BasicSettings {
        let own = data.get(OSCILLATORS.key).and_then(Data::as_list);
        let starting = OSCILLATORS.default.to_data();
        let items = own.or(starting.as_list()).unwrap_or_default();
        let mut oscillators: Vec<BasicOscillator> =
            items.iter().map(BasicOscillator::read).collect();
        while oscillators.len() < PLAYED {
            oscillators.push(BasicOscillator::unset());
        }
        BasicSettings { oscillators }
    }

    fn to_data(&self) -> Data {
        let list = self.list_data();
        let is_starting = list == OSCILLATORS.default.to_data();
        let written = if is_starting { Vec::new() } else { vec![(OSCILLATORS.key, list)] };
        part_data(spec::BASIC, written)
    }

    fn tabs(&self) -> Vec<Tab<BasicSettings, ()>> {
        let columns = self.played().iter().enumerate().map(|(place, oscillator)| {
            let number = place + 1;
            let heading = named(text::MSG_OSCILLATOR_HEADING, &[(fill::NUMBER, number.into())]);
            let rows = oscillator.rows(
                number,
                move |basic: &BasicSettings| &basic.oscillators[place],
                move |basic: &mut BasicSettings| &mut basic.oscillators[place],
            );
            column(Some(&heading), rows)
        });
        oscillators_tab(columns.collect())
    }
}

impl OscillatorSettings for BasicSettings {
    fn compiled(&self, _rate: f64) -> OscillatorPart {
        super::compiled(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::oscillators::testing::{a_round_trip_keeps_what_is_set, part_of};

    fn listed(items: Vec<Data>) -> Data {
        part_of(spec::BASIC, &[(spec::OSCILLATORS, Data::List(items))])
    }

    #[test]
    fn basics_settings_come_back_from_their_data_with_defaults_left_out() {
        let (cents, quieter) = (-7, 60);
        let detuned_pulse = Data::map_of(vec![
            (spec::WAVEFORM, Data::text(spec::PULSE)),
            (spec::DETUNE, Data::whole(cents)),
            (spec::LEVEL, Data::whole(quieter)),
        ]);
        a_round_trip_keeps_what_is_set::<BasicSettings>(&listed(vec![detuned_pulse]));
        let full = 100;
        let starting_saw = Data::map_of(vec![
            (spec::WAVEFORM, Data::text(spec::SAW)),
            (spec::LEVEL, Data::whole(full)),
        ]);
        let starting = BasicSettings::from_data(&listed(vec![starting_saw]));
        assert_eq!(starting.to_data(), part_of(spec::BASIC, &[]));
    }

    #[test]
    fn a_basic_oscillators_detune_refuses_more_than_a_semitone() {
        let mut first = BasicOscillator::unset();
        let (a_semitone, past_it) = (100, 101);
        assert!(first.set_detune(Some(a_semitone)).is_ok());
        assert!(first.set_detune(Some(past_it)).is_err());
        assert_eq!(first.detune(), a_semitone);
    }
}
