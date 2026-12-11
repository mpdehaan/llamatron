// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every built-in synth and effect part in one subtree a part: its description, its object declaring its settings, each
//! with its kind on the instrument page, its default, its label and its limits, its layout, its texts, and its sound.
//! The parts are registered in the lists of their kinds, which a reader sees whole; nothing is found by searching
//! folders, and no part is added from outside the program. The tracker builds the page, the defaults and the spec from
//! the objects, and the engine plays each part's sound.

use llamatron_core::data::Data;
use llamatron_core::editing::control::{Growth, Strides};
use llamatron_strings::synths;
use llamatron_strings::utils::pairs::lookup;

pub mod constants;
pub mod declared;
pub mod drums;
pub mod dsp;
pub mod effects;
pub mod registry;
pub mod synth;
pub mod values;

/// A value a setting starts on, as a table of a part's defaults holds it: nothing, a switch, a whole number, a text, a
/// list or a mapping of names.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Preset {
    Null,
    Flag(bool),
    Whole(i64),
    Text(&'static str),
    List(&'static [Preset]),
    Map(&'static [(&'static str, Preset)]),
}

impl Preset {
    /// The default as the set's data: what a setting holds before anything is written to it.
    pub fn to_data(self) -> Data {
        match self {
            Preset::Null => Data::Null,
            Preset::Flag(flag) => Data::Bool(flag),
            Preset::Whole(number) => Data::whole(number),
            Preset::Text(text) => Data::text(text),
            Preset::List(items) => Data::List(items.iter().copied().map(Preset::to_data).collect()),
            Preset::Map(pairs) => Data::Map(
                pairs.iter().map(|(name, item)| (Data::text(name), item.to_data())).collect(),
            ),
        }
    }

    /// The whole number it holds, where it is one.
    pub fn whole(self) -> Option<i64> {
        match self {
            Preset::Whole(whole) => Some(whole),
            _ => None,
        }
    }

    /// The value a mapping holds under a name, where it is a mapping that holds one.
    pub fn get(self, name: &str) -> Option<Preset> {
        match self {
            Preset::Map(pairs) => lookup(pairs, &name).copied(),
            _ => None,
        }
    }
}

/// The unit a gauge's number is shown in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Percent,
    Milliseconds,
    TenthMilliseconds,
    TenthCents,
    TenthSeconds,
    Hertz,
}

/// How many tenths make a whole, for a unit held in tenths.
const TENTHS: i64 = 10;

impl Unit {
    /// The text a number in the unit is filled into.
    pub const fn template(self) -> &'static str {
        match self {
            Unit::Milliseconds => synths::MSG_MILLISECONDS_SHOWN,
            Unit::TenthMilliseconds => synths::MSG_TENTH_MILLISECONDS_SHOWN,
            Unit::TenthCents => synths::MSG_TENTH_CENTS_SHOWN,
            Unit::TenthSeconds => synths::MSG_TENTH_SECONDS_SHOWN,
            Unit::Hertz => synths::MSG_HERTZ_SHOWN,
            Unit::Percent => synths::MSG_SOUND_PERCENT_SHOWN,
        }
    }

    /// How a gauge of the unit grows: times and rates as they are heard, on a logarithmic scale.
    pub const fn growth(self) -> Growth {
        match self {
            Unit::Milliseconds | Unit::TenthMilliseconds | Unit::TenthSeconds | Unit::Hertz => {
                Growth::Logarithmic
            }
            Unit::TenthCents | Unit::Percent => Growth::Even,
        }
    }

    /// What a number held in the unit is divided by where it is shown.
    pub const fn divisor(self) -> i64 {
        match self {
            Unit::TenthMilliseconds | Unit::TenthCents | Unit::TenthSeconds => TENTHS,
            Unit::Milliseconds | Unit::Hertz | Unit::Percent => 1,
        }
    }

    /// How far a step moves a number in the unit.
    pub const fn strides(self) -> Strides {
        match self {
            Unit::TenthSeconds => Strides::TENTH_SECONDS,
            Unit::Milliseconds => Strides::TIME,
            Unit::Hertz => Strides::HERTZ,
            Unit::Percent => Strides::PERCENT,
            Unit::TenthMilliseconds | Unit::TenthCents => Strides::ONES,
        }
    }
}

/// The most a percent holds.
pub const FULL_PERCENT: i64 = 100;

/// One part, such as an oscillator: its name in the set file and on a picker, what it offers the Mod Matrix and the
/// connections it switches off. Its settings are its object's.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    /// Its name in the set file, and its name as a picker shows it.
    pub name: &'static str,
    pub shown_name: &'static str,
    /// What the part gives the Mod Matrix to read and to move.
    pub offers: MatrixOffers,
    /// The voice's connections the type switches off while it stands in its place, each a sound's setting that
    /// unhooks one, such as Env 2's to the filter: what a low-pass gate in its place makes another part's job.
    pub unhooks: &'static [Disconnection],
}

/// A connection that a type switches off, always or while its object, read from the part's data, says so.
#[derive(Clone, Copy, Debug)]
pub struct Disconnection {
    pub connection: &'static str,
    pub when: Option<fn(&Data) -> bool>,
}

impl Disconnection {
    pub const fn always(connection: &'static str) -> Disconnection {
        Disconnection { connection, when: None }
    }

    pub const fn when(connection: &'static str, holds: fn(&Data) -> bool) -> Disconnection {
        Disconnection { connection, when: Some(holds) }
    }

    /// Whether it switches its connection off for a part holding this data.
    pub fn is_off(&self, part: &Data) -> bool {
        self.when.is_none_or(|holds| holds(part))
    }
}

/// What a part's type gives the Mod Matrix to read and to move, beyond what every instrument has: an oscillator type's
/// names whole, such as `osc1`, a Modulators slot type's each after its slot's name, such as `_rate` after `lfo1`.
#[derive(Clone, Copy, Debug)]
pub struct MatrixOffers {
    pub sources: &'static [&'static str],
    pub destinations: &'static [&'static str],
}

impl MatrixOffers {
    /// Nothing beyond what every instrument has.
    pub const NOTHING: MatrixOffers = MatrixOffers { sources: &[], destinations: &[] };
}
