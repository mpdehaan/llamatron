// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Bitcrush: fewer bits and a lower sample rate, with dither to soften the steps.

pub mod constants;
mod settings;
mod sound;
pub mod text;

pub use self::settings::BitcrushEffect;
pub use self::sound::*;
use crate::constants::spec;
use crate::{Control, Layout, Offers, Part, Preset, Read, Setting, StepFormat};

/// The fewest and the most bits Bitcrush keeps.
const MIN_BITS: i64 = 1;
const MAX_BITS: i64 = 16;
/// The sample rates Bitcrush may hold a sound to, the first leaving it as it is.
pub const CRUSH_RATES: [i64; 11] =
    [0, 32000, 22050, 16000, 11025, 8000, 6000, 4000, 3000, 2000, 1000];

pub static BITS: Setting = Setting {
    key: constants::BITS,
    label: text::MSG_EFFECT_BITS_LABEL,
    shown: Some(text::MSG_EFFECT_BITS_SHOWN),
    control: Control::Number { lowest: MIN_BITS, highest: MAX_BITS },
    default: Preset::Whole(8),
    read: Read::AsWritten,
};
pub static DITHER: Setting = Setting {
    key: constants::DITHER,
    label: text::MSG_EFFECT_DITHER_LABEL,
    shown: Some(text::MSG_EFFECT_DITHER_SHOWN),
    control: Control::Toggle,
    default: Preset::Flag(false),
    read: Read::AsWritten,
};
/// The sample rate it holds a sound to, in hertz; 0 leaves the rate as it is.
pub static RATE: Setting = Setting {
    key: spec::RATE,
    label: text::MSG_EFFECT_RATE_LABEL,
    shown: Some(text::MSG_EFFECT_RATE_SHOWN),
    control: Control::Steps { values: &CRUSH_RATES, format: StepFormat::SampleRate },
    default: Preset::Whole(0),
    read: Read::AsWritten,
};

pub static BITCRUSH: Part = Part {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    settings: &[&BITS, &DITHER, &RATE],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
