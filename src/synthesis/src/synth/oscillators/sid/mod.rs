// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! SID: the home computer chip's voice, its four waves, ring modulation and sync, and an arpeggio of its own.

pub mod arpeggio;
pub mod preset;
pub mod settings;
mod sound;

use llamatron_core::editing::word::Word;
use llamatron_strings::marks;

use self::arpeggio::MOST_INTERVAL;
pub use self::sound::*;
use super::{text, SidWave, DETUNE, FINE};
use crate::constants::spec;
use crate::{Control, Layout, Part, Preset, Setting};

pub static WAVE: Setting = Setting::new(
    spec::WAVE,
    text::MSG_WAVE,
    Control::choice(SidWave::WORDS, &text::MSG_SID_WAVE_NAMES),
    Preset::Text(spec::PULSE),
);
pub static PULSE_WIDTH: Setting = Setting::percent(spec::PULSE_WIDTH, text::MSG_PULSE_WIDTH, 50);
pub static RING_ON: Setting = Setting::off(spec::RING_ON, text::MSG_RING_ON);
pub static SYNC_ON: Setting = Setting::off(spec::SYNC_ON, text::MSG_SYNC_ON);
pub static INTERVAL: Setting = Setting::new(
    spec::INTERVAL,
    text::MSG_INTERVAL,
    Control::bounded(-MOST_INTERVAL, MOST_INTERVAL, marks::MSG_SEMITONES_SHOWN),
    Preset::Whole(7),
);
pub static ARPEGGIO: Setting =
    Setting::new(spec::ARPEGGIO, text::MSG_ARPEGGIO, Control::Arpeggio, Preset::List(&[]));

pub static SID: Part = Part {
    name: spec::SID,
    shown_name: text::MSG_SID_NAME,
    settings: &[&WAVE, &PULSE_WIDTH, &RING_ON, &SYNC_ON, &INTERVAL, &ARPEGGIO, &DETUNE, &FINE],
    layout: Layout::Object,
    starts_on: &[],
    changes: &[],
    offers: super::ONE_OSCILLATOR,
    unhooks: &[],
};
