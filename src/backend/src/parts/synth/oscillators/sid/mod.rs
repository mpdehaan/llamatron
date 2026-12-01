// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! SID: the home computer chip's voice, its four waves, ring modulation and sync, and an arpeggio of its own.

mod sound;

use llamatron_names::spec;
use llamatron_strings::marks;

pub use self::sound::*;
use super::{texts, DETUNE, FINE};
use crate::parts::{Control, Layout, Part, Preset, Setting};

pub static WAVE: Setting = Setting::new(
    spec::WAVE,
    texts::MSG_WAVE,
    Control::choice(
        &[spec::TRIANGLE, spec::SAW, spec::PULSE, spec::NOISE],
        &texts::MSG_SID_WAVE_NAMES,
    ),
    Preset::Text(spec::PULSE),
);
pub static PULSE_WIDTH: Setting = Setting::percent(spec::PULSE_WIDTH, texts::MSG_PULSE_WIDTH, 50);
pub static RING_ON: Setting = Setting::off(spec::RING_ON, texts::MSG_RING_ON);
pub static SYNC_ON: Setting = Setting::off(spec::SYNC_ON, texts::MSG_SYNC_ON);
pub static INTERVAL: Setting = Setting::new(
    spec::INTERVAL,
    texts::MSG_INTERVAL,
    Control::bounded(-24, 24, marks::MSG_SEMITONES_SHOWN),
    Preset::Whole(7),
);
pub static ARPEGGIO: Setting = Setting::new(
    spec::ARPEGGIO,
    texts::MSG_ARPEGGIO,
    Control::Arpeggio,
    Preset::List(&[]),
);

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
