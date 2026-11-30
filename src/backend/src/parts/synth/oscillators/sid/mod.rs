// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! SID: the home computer chip's voice, its four waves, ring modulation and sync, and an arpeggio of its own.

mod sound;

use llamatron_names::spec;
use llamatron_strings::marks;

pub use self::sound::*;
use super::texts;
use super::{DETUNE, FINE};
use crate::parts::{Control, Layout, Part, Preset, Read, Setting, Unit};

pub static WAVE: Setting = Setting {
    key: spec::WAVE,
    label: texts::MSG_WAVE,
    shown: None,
    control: Control::Choice {
        choices: &[spec::TRIANGLE, spec::SAW, spec::PULSE, spec::NOISE],
        names: &texts::MSG_SID_WAVE_NAMES,
    },
    default: Preset::Text(spec::PULSE),
    read: Read::AsWritten,
};
pub static PULSE_WIDTH: Setting = Setting {
    key: spec::PULSE_WIDTH,
    label: texts::MSG_PULSE_WIDTH,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(50),
    read: Read::Fraction,
};
pub static RING_ON: Setting = Setting {
    key: spec::RING_ON,
    label: texts::MSG_RING_ON,
    shown: None,
    control: Control::Toggle,
    default: Preset::Flag(false),
    read: Read::AsWritten,
};
pub static SYNC_ON: Setting = Setting {
    key: spec::SYNC_ON,
    label: texts::MSG_SYNC_ON,
    shown: None,
    control: Control::Toggle,
    default: Preset::Flag(false),
    read: Read::AsWritten,
};
pub static INTERVAL: Setting = Setting {
    key: spec::INTERVAL,
    label: texts::MSG_INTERVAL,
    shown: None,
    control: Control::Bounded {
        lowest: -24,
        highest: 24,
        unit: marks::MSG_SEMITONES_SHOWN,
        zero: None,
    },
    default: Preset::Whole(7),
    read: Read::AsWritten,
};
pub static ARPEGGIO: Setting = Setting {
    key: spec::ARPEGGIO,
    label: texts::MSG_ARPEGGIO,
    shown: None,
    control: Control::Arpeggio,
    default: Preset::List(&[]),
    read: Read::AsWritten,
};

pub static SID: Part = Part {
    name: spec::SID,
    shown_name: texts::MSG_SID_NAME,
    settings: &[
        &WAVE,
        &PULSE_WIDTH,
        &RING_ON,
        &SYNC_ON,
        &INTERVAL,
        &ARPEGGIO,
        &DETUNE,
        &FINE,
    ],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: super::ONE_OSCILLATOR,
    unhooks: &[],
};
