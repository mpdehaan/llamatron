// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drive: a saturating curve, its amount set by how hard the sound is pushed into it.

mod sound;

use llamatron_names::file_format::CURVES;
use llamatron_names::spec;
use llamatron_strings::{labels, synths};

pub use self::sound::*;
use crate::parts::{Control, Layout, Part, Preset, Read, Setting};

pub static DRIVE: Part = Part {
    name: spec::DRIVE,
    settings: &[
        &Setting {
            key: spec::CURVE,
            label: synths::MSG_EFFECT_CURVE_LABEL,
            control: Control::Named {
                choices: CURVES,
                shown: labels::MSG_CURVE_NAMES,
            },
            default: Preset::Text(spec::WARM),
            read: Read::AsWritten,
        },
        &Setting {
            key: spec::AMOUNT,
            label: synths::MSG_EFFECT_AMOUNT_LABEL,
            control: Control::Percent,
            default: Preset::Whole(33),
            read: Read::Fraction,
        },
    ],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
};
