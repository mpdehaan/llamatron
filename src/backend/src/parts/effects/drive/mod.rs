// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drive: a saturating curve, its amount set by how hard the sound is pushed into it.

pub mod names;
mod sound;
pub mod texts;

use llamatron_names::file_format::CURVES;
use llamatron_names::spec;

pub use self::sound::*;
use crate::parts::{Control, Layout, Offers, Part, Preset, Read, Setting, Unit};

pub static DRIVE: Part = Part {
    name: names::NAME,
    shown_name: texts::MSG_NAME_SHOWN,
    settings: &[
        &Setting {
            key: spec::CURVE,
            label: texts::MSG_EFFECT_CURVE_LABEL,
            shown: Some(texts::MSG_EFFECT_CURVE_SHOWN),
            control: Control::Named {
                choices: CURVES,
                shown: texts::MSG_CURVE_NAMES,
            },
            default: Preset::Text(spec::WARM),
            read: Read::AsWritten,
        },
        &Setting {
            key: spec::AMOUNT,
            label: texts::MSG_EFFECT_AMOUNT_LABEL,
            shown: Some(texts::MSG_EFFECT_AMOUNT_SHOWN),
            control: Control::Gauge {
                lowest: 0,
                highest: 100,
                unit: Unit::Percent,
            },
            default: Preset::Whole(33),
            read: Read::Fraction,
        },
    ],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
