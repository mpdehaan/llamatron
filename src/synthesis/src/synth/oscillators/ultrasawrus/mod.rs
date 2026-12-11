// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Ultrasawrus: up to 64 stacked saws in stereo, with more an octave up and down, a sub, saturation and a chorus.

pub mod settings;
mod sound;
mod stack;
pub mod text;

use llamatron_core::editing::word::ClosedSet;

use self::settings::{ChorusAmount, Saws, Width};
pub use self::sound::*;
use crate::constants::spec;
use crate::{Control, Layout, MatrixOffers, Part, Preset, Setting};

pub static SAWS: Setting = Setting::new(
    spec::SAWS,
    text::MSG_SAWS,
    Control::choice(Saws::WORDS, &text::MSG_SAWS_NAMES),
    Preset::Text(spec::SIXTY_FOUR),
);
pub static SPREAD: Setting = Setting::percent(spec::SPREAD, text::MSG_SPREAD, 50);
pub static WIDTH: Setting = Setting::new(
    spec::STEREO_WIDTH,
    text::MSG_WIDTH,
    Control::choice(Width::WORDS, &text::MSG_WIDTH_NAMES),
    Preset::Text(spec::WIDE),
);
pub static LOW_CUT: Setting = Setting::off(spec::LOW_CUT, text::MSG_LOW_CUT);
pub static OCTAVE_UP: Setting = Setting::percent(spec::OCTAVE_UP, text::MSG_OCTAVE_UP, 0);
pub static OCTAVE_DOWN: Setting = Setting::percent(spec::OCTAVE_DOWN, text::MSG_OCTAVE_DOWN, 0);
pub static SUB: Setting = Setting::percent(spec::SUB, text::MSG_SUB, 0);
pub static DRIVE: Setting = Setting::percent(spec::DRIVE, text::MSG_DRIVE, 0);
pub static CHORUS: Setting = Setting::new(
    spec::CHORUS,
    text::MSG_CHORUS,
    Control::choice(ChorusAmount::WORDS, &text::MSG_CHORUS_NAMES),
    Preset::Text(spec::OFF),
);

pub static ULTRASAWRUS: Part = Part {
    name: spec::ULTRASAWRUS,
    shown_name: text::MSG_ULTRASAWRUS_NAME,
    settings: &[&SAWS, &SPREAD, &WIDTH, &LOW_CUT, &OCTAVE_UP, &OCTAVE_DOWN, &SUB, &DRIVE, &CHORUS],
    layout: Layout::Object,
    starts_on: &[(spec::VOICES, Preset::Whole(8))],
    offers: MatrixOffers {
        sources: &[spec::OSC],
        destinations: &[
            spec::PITCH,
            spec::SPREAD,
            spec::OCTAVE_UP,
            spec::OCTAVE_DOWN,
            spec::SUB,
            spec::DRIVE,
        ],
    },
    unhooks: &[],
};
