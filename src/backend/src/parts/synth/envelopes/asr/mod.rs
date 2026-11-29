// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The ASR: an attack to full, held while the key is, then its release, played by the ADSR's sound.

use llamatron_names::spec;

use super::texts;
use super::ATTACK_CURVE;
use crate::parts::{Control, Layout, Offers, Part, Preset, Read, Setting, Unit};

pub static ATTACK: Setting = Setting {
    key: spec::ATTACK,
    label: texts::MSG_ATTACK,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 10000,
        unit: Unit::Milliseconds,
    },
    default: Preset::Whole(5),
    read: Read::Seconds,
};
pub static RELEASE: Setting = Setting {
    key: spec::RELEASE,
    label: texts::MSG_RELEASE,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 10000,
        unit: Unit::Milliseconds,
    },
    default: Preset::Whole(200),
    read: Read::Seconds,
};

pub static ASR: Part = Part {
    name: spec::ASR,
    shown_name: texts::MSG_ASR_NAME,
    settings: &[&ATTACK, &ATTACK_CURVE, &RELEASE],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
