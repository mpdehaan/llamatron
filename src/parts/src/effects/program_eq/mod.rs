// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Program EQ: a passive program equalizer, its low section a boost and a cut at one frequency and its high
//! section a peaking boost with a bandwidth and a shelf cut at a frequency of its own, its knobs from 0 to 10, and a
//! make-up stage after the network that colors gently.

mod adaptors;
pub mod constants;
mod network;
mod sound;
mod steps;
#[cfg(test)]
mod tests;
pub mod text;

use llamatron_strings::synths;

pub use self::sound::*;
use self::steps::{HIGH_STEPS, LOW_STEPS, SHELF_STEPS};
use crate::constants::spec;
use crate::{Column, Control, Layout, LayoutItem, Offers, Part, Preset, Read, Setting};

/// A knob's steps, in percent, and the place the bandwidth starts on, its middle.
const KNOB_STEPS: i64 = 100;
const BANDWIDTH_MIDDLE: i64 = KNOB_STEPS / 2;
const BANDWIDTH_START: f64 = BANDWIDTH_MIDDLE as f64 / KNOB_STEPS as f64;

/// A knob from 0 to 100 percent, which the sound reads as a place from 0 to 1.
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
                unit: synths::MSG_SOUND_PERCENT_SHOWN,
                divisor: 1,
            },
            Preset::Whole(start),
        )
    }
}

pub static LOW_FREQ: Setting = Setting {
    shown: Some(text::MSG_FREQ_SHOWN),
    ..Setting::new(
        constants::LOW_FREQ,
        text::MSG_LOW_FREQ_LABEL,
        LOW_STEPS.control(),
        Preset::Whole(LOW_STEPS.start),
    )
};
pub static LOW_BOOST: Setting =
    knob(constants::LOW_BOOST, text::MSG_LOW_BOOST_LABEL, text::MSG_BOOST_SHOWN, 0);
pub static LOW_ATTEN: Setting =
    knob(constants::LOW_ATTEN, text::MSG_LOW_ATTEN_LABEL, text::MSG_ATTEN_SHOWN, 0);
pub static HIGH_FREQ: Setting = Setting {
    shown: Some(text::MSG_FREQ_SHOWN),
    ..Setting::new(
        constants::HIGH_FREQ,
        text::MSG_HIGH_FREQ_LABEL,
        HIGH_STEPS.control(),
        Preset::Whole(HIGH_STEPS.start),
    )
};
pub static HIGH_BOOST: Setting =
    knob(constants::HIGH_BOOST, text::MSG_HIGH_BOOST_LABEL, text::MSG_BOOST_SHOWN, 0);
pub static BANDWIDTH: Setting = knob(
    constants::BANDWIDTH,
    text::MSG_BANDWIDTH_LABEL,
    text::MSG_BANDWIDTH_SHOWN,
    BANDWIDTH_MIDDLE,
);
pub static HIGH_ATTEN: Setting =
    knob(constants::HIGH_ATTEN, text::MSG_HIGH_ATTEN_LABEL, text::MSG_ATTEN_SHOWN, 0);
pub static SHELF: Setting = Setting {
    shown: Some(text::MSG_SHELF_SHOWN),
    ..Setting::new(
        constants::SHELF,
        text::MSG_SHELF_LABEL,
        SHELF_STEPS.control(),
        Preset::Whole(SHELF_STEPS.start),
    )
};

pub static PROGRAM_EQ: Part = Part {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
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
            heading: Some(text::MSG_LOW_HEADING),
            items: &[
                LayoutItem::Setting(&LOW_FREQ),
                LayoutItem::Setting(&LOW_BOOST),
                LayoutItem::Setting(&LOW_ATTEN),
            ],
        },
        Column {
            heading: Some(text::MSG_HIGH_HEADING),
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
            spec::BLOCK_LOW_FREQ,
            spec::BLOCK_LOW_BOOST,
            spec::BLOCK_LOW_ATTEN,
            spec::BLOCK_HIGH_FREQ,
            spec::BLOCK_HIGH_BOOST,
            spec::BLOCK_BANDWIDTH,
            spec::BLOCK_HIGH_ATTEN,
            spec::BLOCK_SHELF,
        ],
    },
    unhooks: &[],
};
