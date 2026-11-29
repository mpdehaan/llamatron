// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The ADSR: attack, hold, decay, sustain and release, each stage snappy, its attack curved from a swell to a punch.

mod sound;

use llamatron_names::spec;

pub use self::sound::*;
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
pub static HOLD: Setting = Setting {
    key: spec::HOLD,
    label: texts::MSG_HOLD,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 2000,
        unit: Unit::Milliseconds,
    },
    default: Preset::Whole(0),
    read: Read::Seconds,
};
pub static DECAY: Setting = Setting {
    key: spec::DECAY,
    label: texts::MSG_DECAY,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 10000,
        unit: Unit::Milliseconds,
    },
    default: Preset::Whole(300),
    read: Read::Seconds,
};
pub static SNAP: Setting = Setting {
    key: spec::SNAP,
    label: texts::MSG_SNAP,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(0),
    read: Read::Fraction,
};
pub static SUSTAIN: Setting = Setting {
    key: spec::SUSTAIN,
    label: texts::MSG_SUSTAIN,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(60),
    read: Read::Fraction,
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

pub static ADSR: Part = Part {
    name: spec::ADSR,
    shown_name: texts::MSG_ADSR_NAME,
    settings: &[
        &ATTACK,
        &ATTACK_CURVE,
        &HOLD,
        &DECAY,
        &SNAP,
        &SUSTAIN,
        &RELEASE,
    ],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
