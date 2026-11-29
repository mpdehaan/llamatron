// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Basic: one plain wave, its Wave, Detune, Fine and Level in a column of its own, which the Oscillators tab draws.

mod sound;

use llamatron_names::spec;

pub use self::sound::*;
use super::texts;
use crate::parts::{Control, Layout, Part, Preset, Read, Setting};

pub static OSCILLATORS: Setting = Setting {
    key: spec::OSCILLATORS,
    label: texts::MSG_OSCILLATORS,
    shown: None,
    control: Control::ByTab,
    default: Preset::List(&[Preset::Map(&[(spec::WAVEFORM, Preset::Text(spec::SAW))])]),
    read: Read::AsWritten,
};

/// What each of Basic's oscillators holds unless set: no wave, in tune, at full level.
pub static OSCILLATOR_DEFAULTS: Preset = Preset::Map(&[
    (spec::WAVEFORM, Preset::Text(spec::OFF)),
    (spec::DETUNE, Preset::Whole(0)),
    (spec::FINE, Preset::Whole(0)),
    (spec::LEVEL, Preset::Whole(FULL_LEVEL)),
]);
/// An oscillator's Level at full, in percent.
const FULL_LEVEL: i64 = 100;

pub static BASIC: Part = Part {
    name: spec::BASIC,
    shown_name: texts::MSG_BASIC_NAME,
    settings: &[&OSCILLATORS],
    layout: Layout::Items(&[]),
    starts_on: &[],
    changes: &[],
    offers: super::ONE_OSCILLATOR,
};
