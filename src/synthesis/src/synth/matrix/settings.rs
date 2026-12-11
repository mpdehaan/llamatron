// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A Mod Matrix route's settings as an object: what it reads, what scales it, what it moves, which way and how far.
//! Its source, via and destination are names the matrix reads, some made from a number, such as `cc74`, so it holds
//! them as text and its setters ask the matrix whether it reads each.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::row::SettingRow;
use llamatron_core::editing::tab::Tab;
use llamatron_core::editing::value::ValueAccess;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named, synths};

use super::slot::{AMOUNT, DESTINATION, POLARITY, SOURCE, VIA};
use super::{reads_destination, reads_source};
use crate::constants::spec;
use crate::settings::{part_data, Chosen, Whole, Written};
use crate::synth::one_column_tab;
use crate::Setting;

/// Whether a route that reads a source swinging both ways moves its destination both ways, or one way alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Polarity {
    Bipolar,
    Unipolar,
}

impl ClosedSet for Polarity {
    const ALL: &'static [Polarity] = &[Polarity::Bipolar, Polarity::Unipolar];
    const WORDS: &'static [&'static str] = &[spec::BIPOLAR, spec::UNIPOLAR];
}

#[derive(Clone, Debug, PartialEq)]
pub struct MatrixRoute {
    source: Option<String>,
    via: Option<String>,
    destination: Option<String>,
    polarity: Chosen<Polarity>,
    amount: Whole,
}

/// Which of a route's names a row reads and stores.
#[derive(Clone, Copy)]
enum RouteName {
    Source,
    Via,
    Destination,
}

impl MatrixRoute {
    /// What it reads; none where it reads nothing.
    pub fn source(&self) -> &str {
        self.source.as_deref().unwrap_or(spec::NONE)
    }

    pub fn set_source(&mut self, name: Option<String>) -> Result<(), Refusal> {
        self.source = checked(&SOURCE, name, reads_source)?;
        Ok(())
    }

    /// What scales what it reads; none where nothing does.
    pub fn via(&self) -> &str {
        self.via.as_deref().unwrap_or(spec::NONE)
    }

    pub fn set_via(&mut self, name: Option<String>) -> Result<(), Refusal> {
        self.via = checked(&VIA, name, reads_source)?;
        Ok(())
    }

    /// What it moves; none where it moves nothing.
    pub fn destination(&self) -> &str {
        self.destination.as_deref().unwrap_or(spec::NONE)
    }

    pub fn set_destination(&mut self, name: Option<String>) -> Result<(), Refusal> {
        self.destination = checked(&DESTINATION, name, reads_destination)?;
        Ok(())
    }

    pub fn polarity(&self) -> Polarity {
        self.polarity.played()
    }

    pub fn set_polarity(&mut self, polarity: Option<Polarity>) -> Result<(), Refusal> {
        self.polarity.set(polarity)
    }

    /// How far it moves its destination, in percent either way.
    pub fn amount(&self) -> i64 {
        self.amount.played()
    }

    pub fn set_amount(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.amount.set(percent)
    }

    /// How far it moves its destination, as a share either way, as the matrix reads it.
    pub fn amount_share(&self) -> f64 {
        self.amount.as_read()
    }

    /// Whether it moves its destination one way alone.
    pub fn is_unipolar(&self) -> bool {
        self.polarity() == Polarity::Unipolar
    }

    fn name(&self, which: RouteName) -> &Option<String> {
        match which {
            RouteName::Source => &self.source,
            RouteName::Via => &self.via,
            RouteName::Destination => &self.destination,
        }
    }

    fn set_name(&mut self, which: RouteName, name: Option<String>) -> Result<(), Refusal> {
        match which {
            RouteName::Source => self.set_source(name),
            RouteName::Via => self.set_via(name),
            RouteName::Destination => self.set_destination(name),
        }
    }
}

/// A name a route stores, refused where the matrix does not read it; none stands for leaving it out.
fn checked(
    setting: &Setting,
    name: Option<String>,
    reads: fn(&str) -> bool,
) -> Result<Option<String>, Refusal> {
    let Some(name) = name.filter(|name| name != spec::NONE) else {
        return Ok(None);
    };
    if reads(&name) {
        return Ok(Some(name));
    }
    let words = [(fill::NAME, setting.key.into()), (fill::VALUE, name.as_str().into())];
    Err(Refusal::new(named(errors::ERR_NOT_READ_BY_MATRIX, &words)))
}

/// A name a route holds as the data holds it; nothing where it is left out or names what the matrix does not read.
fn read_name(setting: &Setting, data: &Data, reads: fn(&str) -> bool) -> Option<String> {
    let held = data.get(setting.key).and_then(Data::as_str)?;
    (held != spec::NONE && reads(held)).then(|| held.to_string())
}

/// The row of one of a route's names, reading and storing it as text.
fn name_row(setting: &'static Setting, which: RouteName) -> SettingRow<MatrixRoute, ()> {
    let value = ValueAccess::of(
        move |route: &MatrixRoute| route.name(which).clone(),
        move |route: &mut MatrixRoute, name: Option<String>| route.set_name(which, name),
        move |route: &MatrixRoute| {
            route.name(which).clone().unwrap_or_else(|| spec::NONE.to_string())
        },
    );
    setting.row(value)
}

impl SavedObject for MatrixRoute {
    fn from_data(data: &Data) -> MatrixRoute {
        MatrixRoute {
            source: read_name(&SOURCE, data, reads_source),
            via: read_name(&VIA, data, reads_source),
            destination: read_name(&DESTINATION, data, reads_destination),
            polarity: Chosen::read(&POLARITY, data),
            amount: Whole::read(&AMOUNT, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        let names = [(&SOURCE, &self.source), (&VIA, &self.via), (&DESTINATION, &self.destination)];
        for (setting, name) in names {
            written.extend(name.as_ref().map(|name| (setting.key, Data::text(name))));
        }
        self.polarity.write(&mut written);
        self.amount.write(&mut written);
        part_data(spec::MATRIX, written)
    }

    fn tabs(&self) -> Vec<Tab<MatrixRoute, ()>> {
        one_column_tab(
            synths::MSG_MATRIX_TAB,
            vec![
                name_row(&SOURCE, RouteName::Source),
                name_row(&VIA, RouteName::Via),
                name_row(&DESTINATION, RouteName::Destination),
                self.polarity.row(|o: &MatrixRoute| &o.polarity, |o, v| o.set_polarity(v)),
                self.amount.row(|o: &MatrixRoute| &o.amount, |o, v| o.set_amount(v)),
            ],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn a_routes_settings_come_back_from_their_data_with_defaults_left_out() {
        let half_way_down = -50;
        let set = part_of(
            spec::MATRIX,
            &[
                (spec::SOURCE, Data::text(spec::LFO1)),
                (spec::DESTINATION, Data::text(spec::LFO2_RATE)),
                (spec::AMOUNT, Data::whole(half_way_down)),
            ],
        );
        a_round_trip_keeps_what_is_set::<MatrixRoute>(&set);
        let starting = MatrixRoute::from_data(&part_of(spec::MATRIX, &[]));
        assert_eq!(starting.to_data(), part_of(spec::MATRIX, &[]));
    }

    #[test]
    fn a_route_refuses_a_name_the_matrix_does_not_read_and_an_amount_past_full() {
        let mut route = MatrixRoute::from_data(&part_of(spec::MATRIX, &[]));
        let (no_such_source, a_cc) = ("lfo9", "cc74");
        assert!(route.set_source(Some(no_such_source.to_string())).is_err());
        assert!(route.set_source(Some(a_cc.to_string())).is_ok());
        assert_eq!(route.source(), a_cc);
        let (full, past_it) = (100, 101);
        assert!(route.set_amount(Some(-full)).is_ok());
        assert!(route.set_amount(Some(past_it)).is_err());
    }
}
