// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Basic: one plain wave, its Wave, Detune, Fine and Level in a column of its own.

mod sound;

use llamatron_names::file_format::OSCILLATOR_WAVEFORMS;
use llamatron_names::spec;

pub use self::sound::*;
use super::texts;
use crate::parts::{Control, Layout, LayoutItem, List, Offers, Part, Preset, Read, Setting, Unit};

pub static OSCILLATORS: Setting = Setting {
    key: spec::OSCILLATORS,
    label: texts::MSG_OSCILLATORS,
    shown: None,
    control: Control::ByTab,
    default: Preset::List(&[Preset::Map(&[(spec::WAVEFORM, Preset::Text(spec::SAW))])]),
    read: Read::AsWritten,
};

/// How many of its oscillators Basic plays: its first alone, a set from before it had one keeping only that.
pub const PLAYED: usize = 1;
/// How far an oscillator's Detune reaches either way, in cents, and its Fine, in tenths of a cent.
const MOST_DETUNE_CENTS: i64 = 100;
const MOST_FINE_TENTHS: i64 = 100;
/// An oscillator's Level at full, in percent.
const FULL_LEVEL: i64 = 100;

/// Each oscillator's Wave, none where it is off.
pub static WAVEFORM: Setting = Setting {
    key: spec::WAVEFORM,
    label: texts::MSG_OSCILLATOR_HEADING,
    shown: Some(texts::MSG_SHORT_WAVE),
    control: Control::Choice {
        choices: OSCILLATOR_WAVEFORMS,
        names: &texts::MSG_WAVEFORM_NAMES,
    },
    default: Preset::Text(spec::OFF),
    read: Read::AsWritten,
};
/// Each oscillator's Detune in cents.
pub static DETUNE: Setting = Setting {
    key: spec::DETUNE,
    label: texts::MSG_OSCILLATOR_DETUNE,
    shown: Some(texts::MSG_SHORT_DETUNE),
    control: Control::Bounded {
        lowest: -MOST_DETUNE_CENTS,
        highest: MOST_DETUNE_CENTS,
        unit: texts::MSG_CENTS,
        zero: None,
    },
    default: Preset::Whole(0),
    read: Read::AsWritten,
};
/// Each oscillator's Fine in tenths of a cent.
pub static FINE: Setting = Setting {
    key: spec::FINE,
    label: texts::MSG_OSCILLATOR_FINE,
    shown: Some(texts::MSG_SHORT_FINE),
    control: Control::Gauge {
        lowest: -MOST_FINE_TENTHS,
        highest: MOST_FINE_TENTHS,
        unit: Unit::TenthCents,
    },
    default: Preset::Whole(0),
    read: Read::AsWritten,
};
/// Each oscillator's Level in percent.
pub static LEVEL: Setting = Setting {
    key: spec::LEVEL,
    label: texts::MSG_OSCILLATOR_LEVEL,
    shown: Some(texts::MSG_SHORT_LEVEL),
    control: Control::Gauge {
        lowest: 0,
        highest: FULL_LEVEL,
        unit: Unit::Percent,
    },
    default: Preset::Whole(FULL_LEVEL),
    read: Read::AsWritten,
};

pub static BASIC: Part = Part {
    name: spec::BASIC,
    shown_name: texts::MSG_BASIC_NAME,
    settings: &[&OSCILLATORS],
    // Each oscillator a column of its own, its Wave under its heading.
    layout: Layout::List(List {
        key: spec::OSCILLATORS,
        count: PLAYED,
        heading: texts::MSG_OSCILLATOR_HEADING,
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
        destinations: &[
            spec::PITCH,
            spec::PULSE_WIDTH,
            spec::DETUNE,
            spec::FINE,
            spec::LEVEL,
        ],
    },
    unhooks: &[],
};
