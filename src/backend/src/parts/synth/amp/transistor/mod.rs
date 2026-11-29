// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Transistor amp: the classic monosynths' discrete VCA, warming its loudest notes and leaking a little when
//! shut. Its settings are its own circuit's, set only in the file.

use llamatron_names::spec;

use super::texts;
use super::{DRIVE, RESPONSE};
use crate::parts::{Control, Layout, Offers, Part, Preset, Read, Setting, Unit};

pub static BLEED: Setting = Setting {
    key: spec::BLEED,
    label: texts::MSG_BLEED,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(5),
    read: Read::Fraction,
};

pub static TRANSISTOR: Part = Part {
    name: spec::TRANSISTOR,
    shown_name: texts::MSG_TRANSISTOR_NAME,
    settings: &[&RESPONSE, &DRIVE, &BLEED],
    layout: Layout::Items(&[]),
    starts_on: &[(spec::RESPONSE, Preset::Whole(30))],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
