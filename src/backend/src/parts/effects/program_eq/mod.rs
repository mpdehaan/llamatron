// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Program EQ: a passive program equalizer, its low section a boost and a cut at one frequency and its high
//! section a peaking boost with a bandwidth and a shelf cut at a frequency of its own, its knobs from 0 to 10, and a
//! make-up stage after the network that colors gently.

mod adaptors;
pub mod names;
mod network;
mod sound;
mod steps;
#[cfg(test)]
mod tests;
pub mod texts;

use llamatron_names::spec;

pub use self::sound::*;
use self::steps::{HIGH_START, LOW_START, SHELF_START};
use crate::parts::{Column, Control, Layout, LayoutItem, Offers, Part, Preset, Read, Setting};

/// A knob's steps, a tenth of a mark each from 0 to 10, and the place the bandwidth starts on, its middle.
const KNOB_STEPS: i64 = 100;
const KNOB_DIVISOR: i64 = 10;
const BANDWIDTH_MIDDLE: i64 = KNOB_STEPS / 2;
const BANDWIDTH_START: f64 = BANDWIDTH_MIDDLE as f64 / KNOB_STEPS as f64;

/// A knob from 0.0 to 10.0, in tenths, which the sound reads as a place from 0 to 1.
const fn knob(key: &'static str, label: &'static str, shown: &'static str, start: i64) -> Setting {
    Setting {
        shown: Some(shown),
        read: Read::Fraction,
        ..Setting::new(
            key,
            label,
            Control::Scaled {
                lowest: 0,
                highest: KNOB_STEPS,
                unit: texts::MSG_KNOB_SHOWN,
                divisor: KNOB_DIVISOR,
            },
            Preset::Whole(start),
        )
    }
}

const LOW_CHOICES: [&str; 7] = [
    names::HZ_20,
    names::HZ_30,
    names::HZ_45,
    names::HZ_60,
    names::HZ_80,
    names::HZ_100,
    names::HZ_150,
];
const HIGH_CHOICES: [&str; 10] = [
    names::KHZ_2,
    names::KHZ_3,
    names::KHZ_4,
    names::KHZ_5,
    names::KHZ_6_5,
    names::KHZ_8,
    names::KHZ_10,
    names::KHZ_12,
    names::KHZ_16,
    names::KHZ_20,
];
const SHELF_CHOICES: [&str; 5] = [
    names::KHZ_5,
    names::KHZ_7_5,
    names::KHZ_10,
    names::KHZ_15,
    names::KHZ_20,
];

pub static LOW_FREQ: Setting = Setting {
    shown: Some(texts::MSG_FREQ_SHOWN),
    ..Setting::new(
        names::LOW_FREQ,
        texts::MSG_LOW_FREQ_LABEL,
        Control::choice(&LOW_CHOICES, &texts::MSG_LOW_FREQ_NAMES),
        Preset::Text(LOW_START),
    )
};
pub static LOW_BOOST: Setting = knob(
    names::LOW_BOOST,
    texts::MSG_LOW_BOOST_LABEL,
    texts::MSG_BOOST_SHOWN,
    0,
);
pub static LOW_ATTEN: Setting = knob(
    names::LOW_ATTEN,
    texts::MSG_LOW_ATTEN_LABEL,
    texts::MSG_ATTEN_SHOWN,
    0,
);
pub static HIGH_FREQ: Setting = Setting {
    shown: Some(texts::MSG_FREQ_SHOWN),
    ..Setting::new(
        names::HIGH_FREQ,
        texts::MSG_HIGH_FREQ_LABEL,
        Control::choice(&HIGH_CHOICES, &texts::MSG_HIGH_FREQ_NAMES),
        Preset::Text(HIGH_START),
    )
};
pub static HIGH_BOOST: Setting = knob(
    names::HIGH_BOOST,
    texts::MSG_HIGH_BOOST_LABEL,
    texts::MSG_BOOST_SHOWN,
    0,
);
pub static BANDWIDTH: Setting = knob(
    names::BANDWIDTH,
    texts::MSG_BANDWIDTH_LABEL,
    texts::MSG_BANDWIDTH_SHOWN,
    BANDWIDTH_MIDDLE,
);
pub static HIGH_ATTEN: Setting = knob(
    names::HIGH_ATTEN,
    texts::MSG_HIGH_ATTEN_LABEL,
    texts::MSG_ATTEN_SHOWN,
    0,
);
pub static SHELF: Setting = Setting {
    shown: Some(texts::MSG_SHELF_SHOWN),
    ..Setting::new(
        names::SHELF,
        texts::MSG_SHELF_LABEL,
        Control::choice(&SHELF_CHOICES, &texts::MSG_SHELF_NAMES),
        Preset::Text(SHELF_START),
    )
};

pub static PROGRAM_EQ: Part = Part {
    name: names::NAME,
    shown_name: texts::MSG_NAME_SHOWN,
    settings: &[
        &LOW_FREQ,
        &LOW_BOOST,
        &LOW_ATTEN,
        &HIGH_FREQ,
        &HIGH_BOOST,
        &BANDWIDTH,
        &HIGH_ATTEN,
        &SHELF,
    ],
    layout: Layout::Columns(&[
        Column {
            heading: Some(texts::MSG_LOW_HEADING),
            items: &[
                LayoutItem::Setting(&LOW_FREQ),
                LayoutItem::Setting(&LOW_BOOST),
                LayoutItem::Setting(&LOW_ATTEN),
            ],
        },
        Column {
            heading: Some(texts::MSG_HIGH_HEADING),
            items: &[
                LayoutItem::Setting(&HIGH_FREQ),
                LayoutItem::Setting(&HIGH_BOOST),
                LayoutItem::Setting(&BANDWIDTH),
                LayoutItem::Setting(&HIGH_ATTEN),
                LayoutItem::Setting(&SHELF),
            ],
        },
    ]),
    starts_on: &[],
    changes: &[],
    offers: Offers {
        sources: &[],
        destinations: &[
            spec::BLOCK_LOW_BOOST,
            spec::BLOCK_LOW_ATTEN,
            spec::BLOCK_HIGH_BOOST,
            spec::BLOCK_BANDWIDTH,
            spec::BLOCK_HIGH_ATTEN,
        ],
    },
    unhooks: &[],
};
