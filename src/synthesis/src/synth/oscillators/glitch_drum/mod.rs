// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Glitch1: six tones struck together, for kicks above all, with an envelope of their own.

pub mod settings;
mod sound;
pub mod text;
pub mod waves;

use llamatron_core::editing::format::Zone;
use llamatron_core::editing::word::ClosedSet;

use self::settings::GlitchDrumMode;
pub use self::sound::*;
use self::waves::WaveSource;
use super::grain::GRAIN;
use crate::constants::spec;
use crate::{
    Control, Disconnection, Layout, MatrixOffers, Part, Preset, Read, Setting, Unit, FULL_PERCENT,
};

pub const MOST_BEND: i64 = 72;
pub const LONGEST_HOLD_MS: i64 = 500;
pub const SHORTEST_DECAY_MS: i64 = 10;
pub const LONGEST_DECAY_MS: i64 = 8000;
pub const SHORTEST_BEND_MS: i64 = 5;
pub const LONGEST_BEND_MS: i64 = 1000;

pub static MODE: Setting = Setting::new(
    spec::MODE,
    text::MSG_MODE,
    Control::choice(GlitchDrumMode::WORDS, &text::MSG_MODE_NAMES),
    Preset::Text(spec::BENT),
);
pub static SOURCE: Setting = Setting::new(
    spec::SOURCE,
    text::MSG_SOURCE,
    Control::choice(WaveSource::WORDS, &text::MSG_SOURCE_NAMES),
    Preset::Text(spec::WAVES),
);
pub static HARMONICS: Setting = Setting::percent(spec::HARMONICS, text::MSG_HARMONICS, 10);
pub static SPREAD: Setting = Setting::percent(spec::SPREAD, text::MSG_SPREAD, 0);
pub static MORPH: Setting = Setting::percent(spec::MORPH, text::MSG_MORPH, 0);
pub static FOLD: Setting = Setting::percent(spec::FOLD, text::MSG_FOLD, 10);
pub static ATTACK: Setting = Setting {
    read: Read::Fraction,
    ..Setting::new(
        spec::ATTACK,
        text::MSG_ATTACK,
        Control::Zoned {
            highest: FULL_PERCENT,
            zones: &[
                Zone::from(0, text::MSG_NOISE),
                Zone::from(40, text::MSG_POP),
                Zone::from(70, text::MSG_SLOW),
            ],
        },
        Preset::Whole(50),
    )
};
pub static HOLD: Setting = milliseconds(
    spec::HOLD,
    text::MSG_HOLD,
    MillisecondLimits { lowest: 0, highest: LONGEST_HOLD_MS },
    12,
);
pub static DECAY: Setting = milliseconds(
    spec::DECAY,
    text::MSG_DECAY,
    MillisecondLimits { lowest: SHORTEST_DECAY_MS, highest: LONGEST_DECAY_MS },
    420,
);
pub static CURVE: Setting = Setting::percent(spec::CURVE, text::MSG_CURVE, 60);
pub static BEND: Setting = Setting::new(
    spec::BEND,
    text::MSG_BEND,
    Control::bounded(0, MOST_BEND, text::MSG_SEMITONES),
    Preset::Whole(36),
);
pub static BEND_TIME: Setting = milliseconds(
    spec::BEND_TIME,
    text::MSG_BEND_TIME,
    MillisecondLimits { lowest: SHORTEST_BEND_MS, highest: LONGEST_BEND_MS },
    40,
);

#[derive(Clone, Copy)]
struct MillisecondLimits {
    lowest: i64,
    highest: i64,
}

const fn milliseconds(
    key: &'static str,
    label: &'static str,
    range: MillisecondLimits,
    default: i64,
) -> Setting {
    Setting {
        read: Read::Seconds,
        ..Setting::new(
            key,
            label,
            Control::gauge(range.lowest, range.highest, Unit::Milliseconds),
            Preset::Whole(default),
        )
    }
}

pub static GLITCH_DRUM: Part = Part {
    name: spec::GLITCH_DRUM,
    shown_name: text::MSG_GLITCH_DRUM_NAME,
    settings: &[
        &MODE, &SOURCE, &HARMONICS, &SPREAD, &MORPH, &FOLD, &GRAIN, &ATTACK, &HOLD, &DECAY, &CURVE,
        &BEND, &BEND_TIME,
    ],
    layout: Layout::Object,
    starts_on: &[(spec::VOICES, Preset::Whole(1))],
    offers: MatrixOffers {
        sources: &[spec::OSC],
        destinations: &[
            spec::PITCH,
            spec::HARMONICS,
            spec::SPREAD,
            spec::MORPH,
            spec::FOLD,
            spec::GRAIN,
            spec::ATTACK,
            spec::HOLD,
            spec::DECAY,
            spec::CURVE,
            spec::BEND,
            spec::BEND_TIME,
        ],
    },
    unhooks: &[Disconnection::always(spec::DISCONNECT_AMP)],
};
