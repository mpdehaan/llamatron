// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Diode: a ladder of diodes, softer and squelchier, and in its Modded circuit the oscillator moving its cutoff.

mod sound;

use llamatron_names::{spec, words};

pub use self::sound::*;
use super::texts;
use super::{CUTOFF, DRIVE, ENV_AMOUNT, KEY_TRACK, RESONANCE};
use crate::parts::{
    Condition, Control, Layout, LayoutItem, Offers, Part, Preset, Read, Setting, Unit,
};

pub static CIRCUIT: Setting = Setting {
    key: words::CIRCUIT,
    label: texts::MSG_CIRCUIT,
    shown: None,
    control: Control::Choice {
        choices: &[spec::STOCK, words::MODDED],
        names: &texts::MSG_CIRCUITS,
    },
    default: Preset::Text(spec::STOCK),
    read: Read::AsWritten,
};
pub static FILTER_FM: Setting = Setting {
    key: spec::FILTER_FM,
    label: texts::MSG_FILTER_FM,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(0),
    read: Read::Fraction,
};

pub static DIODE: Part = Part {
    name: spec::DIODE,
    shown_name: texts::MSG_DIODE_NAME,
    settings: &[
        &CIRCUIT,
        &CUTOFF,
        &RESONANCE,
        &ENV_AMOUNT,
        &FILTER_FM,
        &KEY_TRACK,
        &DRIVE,
    ],
    layout: Layout::Items(&[
        LayoutItem::Setting(&CIRCUIT),
        LayoutItem::Setting(&CUTOFF),
        LayoutItem::Setting(&RESONANCE),
        LayoutItem::Setting(&ENV_AMOUNT),
        // The Filter FM is a modification: it shows only with the Circuit set to Modded.
        LayoutItem::When(Condition::Is(words::CIRCUIT, words::MODDED), &FILTER_FM),
        LayoutItem::Setting(&KEY_TRACK),
        LayoutItem::Setting(&DRIVE),
    ]),
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
