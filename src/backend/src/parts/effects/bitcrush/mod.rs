// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Bitcrush: fewer bits and a lower sample rate, with dither to soften the steps.

pub mod names;
mod sound;
pub mod texts;

use llamatron_names::spec;

pub use self::sound::*;
use crate::parts::{Control, Layout, Offers, Part, Preset, Read, Setting};

/// The fewest and the most bits Bitcrush keeps.
const MIN_BITS: i64 = 1;
const MAX_BITS: i64 = 16;
/// The sample rates Bitcrush may hold a sound to, the first leaving it as it is.
pub const CRUSH_RATES: [i64; 11] = [
    0, 32000, 22050, 16000, 11025, 8000, 6000, 4000, 3000, 2000, 1000,
];

pub static BITCRUSH: Part = Part {
    name: names::NAME,
    shown_name: texts::MSG_NAME_SHOWN,
    settings: &[
        &Setting {
            key: names::BITS,
            label: texts::MSG_EFFECT_BITS_LABEL,
            shown: Some(texts::MSG_EFFECT_BITS_SHOWN),
            control: Control::Number {
                lowest: MIN_BITS,
                highest: MAX_BITS,
            },
            default: Preset::Whole(8),
            read: Read::AsWritten,
        },
        &Setting {
            key: names::DITHER,
            label: texts::MSG_EFFECT_DITHER_LABEL,
            shown: Some(texts::MSG_EFFECT_DITHER_SHOWN),
            control: Control::Toggle,
            default: Preset::Flag(false),
            read: Read::AsWritten,
        },
        &Setting {
            key: spec::RATE,
            label: texts::MSG_EFFECT_RATE_LABEL,
            shown: Some(texts::MSG_EFFECT_RATE_SHOWN),
            control: Control::SampleRate {
                rates: &CRUSH_RATES,
            },
            default: Preset::Whole(0),
            read: Read::AsWritten,
        },
    ],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
