// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Basic: one plain wave, its Wave, Detune, Fine and Level in a column of its own.

pub mod preset;
mod sound;

pub use self::sound::*;
use super::text;
use crate::constants::file_format::OSCILLATOR_WAVEFORMS;
use crate::constants::spec;
use crate::{Control, Layout, LayoutItem, List, Offers, Part, Preset, Setting, Unit};

pub static OSCILLATORS: Setting = Setting::new(
    spec::OSCILLATORS,
    text::MSG_OSCILLATORS,
    Control::ByTab,
    Preset::List(&[Preset::Map(&[(spec::WAVEFORM, Preset::Text(spec::SAW))])]),
);

/// How many of its oscillators Basic plays: its first alone, a set from before it had one keeping only that.
pub const PLAYED: usize = 1;
/// How far an oscillator's Detune reaches either way, in cents, and its Fine, in tenths of a cent.
const MOST_DETUNE_CENTS: i64 = 100;
const MOST_FINE_TENTHS: i64 = 100;
/// An oscillator's Level at full, in percent.
const FULL_LEVEL: i64 = 100;

/// Each oscillator's Wave, none where it is off.
pub static WAVEFORM: Setting = Setting {
    shown: Some(text::MSG_SHORT_WAVE),
    ..Setting::new(
        spec::WAVEFORM,
        text::MSG_OSCILLATOR_HEADING,
        Control::choice(OSCILLATOR_WAVEFORMS, &text::MSG_WAVEFORM_NAMES),
        Preset::Text(spec::OFF),
    )
};
/// Each oscillator's Detune in cents.
pub static DETUNE: Setting = Setting {
    shown: Some(text::MSG_SHORT_DETUNE),
    ..Setting::new(
        spec::DETUNE,
        text::MSG_OSCILLATOR_DETUNE,
        Control::bounded(-MOST_DETUNE_CENTS, MOST_DETUNE_CENTS, text::MSG_CENTS),
        Preset::Whole(0),
    )
};
/// Each oscillator's Fine in tenths of a cent.
pub static FINE: Setting = Setting {
    shown: Some(text::MSG_SHORT_FINE),
    ..Setting::new(
        spec::FINE,
        text::MSG_OSCILLATOR_FINE,
        Control::gauge(-MOST_FINE_TENTHS, MOST_FINE_TENTHS, Unit::TenthCents),
        Preset::Whole(0),
    )
};
/// Each oscillator's Level in percent.
pub static LEVEL: Setting = Setting {
    shown: Some(text::MSG_SHORT_LEVEL),
    ..Setting::new(
        spec::LEVEL,
        text::MSG_OSCILLATOR_LEVEL,
        Control::gauge(0, FULL_LEVEL, Unit::Percent),
        Preset::Whole(FULL_LEVEL),
    )
};

pub static BASIC: Part = Part {
    name: spec::BASIC,
    shown_name: text::MSG_BASIC_NAME,
    settings: &[&OSCILLATORS],
    // Each oscillator a column of its own, its Wave under its heading.
    layout: Layout::List(List {
        key: spec::OSCILLATORS,
        count: PLAYED,
        heading: text::MSG_OSCILLATOR_HEADING,
        items: &[
            LayoutItem::Setting(&WAVEFORM),
            LayoutItem::Setting(&DETUNE),
            LayoutItem::Setting(&FINE),
            LayoutItem::Setting(&LEVEL),
        ],
    }),
    starts_on: &[],
    changes: &[],
    // One oscillator's sources and destinations, and its Level.
    offers: Offers {
        sources: super::ONE_OSCILLATOR.sources,
        destinations: &[spec::PITCH, spec::PULSE_WIDTH, spec::DETUNE, spec::FINE, spec::LEVEL],
    },
    unhooks: &[],
};
