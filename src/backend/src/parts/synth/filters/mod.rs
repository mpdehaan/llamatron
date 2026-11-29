// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The filters: every type a voice's Filter may be, registered in one list, and the settings most of them share,
//! each type's own in its folder.

pub mod diode;
pub mod ladder;
pub mod low_pass_gate;
pub mod multimode;
pub mod ota;
pub mod sallen_key;
pub mod texts;

use llamatron_names::spec;

use crate::parts::{Control, Part, Preset, Read, Setting, Unit};

pub static CUTOFF: Setting = Setting {
    key: spec::CUTOFF,
    label: texts::MSG_CUTOFF,
    shown: None,
    control: Control::Gauge {
        lowest: 20,
        highest: 18000,
        unit: Unit::Hertz,
    },
    default: Preset::Whole(1200),
    read: Read::AsWritten,
};

pub static RESONANCE: Setting = Setting {
    key: spec::RESONANCE,
    label: texts::MSG_RESONANCE,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(25),
    read: Read::Fraction,
};

pub static ENV_AMOUNT: Setting = Setting {
    key: spec::ENV_AMOUNT,
    label: texts::MSG_ENV_AMOUNT,
    shown: None,
    control: Control::Bounded {
        lowest: -100,
        highest: 100,
        unit: texts::MSG_SIGNED_PERCENT,
        zero: None,
    },
    default: Preset::Whole(50),
    read: Read::Fraction,
};

pub static KEY_TRACK: Setting = Setting {
    key: spec::KEY_TRACK,
    label: texts::MSG_KEY_TRACK,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(50),
    read: Read::Fraction,
};

pub static DRIVE: Setting = Setting {
    key: spec::DRIVE,
    label: texts::MSG_DRIVE,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(0),
    read: Read::Fraction,
};

/// Every filter type, the one list of them.
pub static FILTERS: &[&Part] = &[
    &diode::DIODE,
    &ladder::LADDER,
    &low_pass_gate::LOW_PASS_GATE,
    &multimode::MULTIMODE,
    &ota::OTA,
    &sallen_key::SALLEN_KEY,
];

/// The description of the filter type of a name, where one is registered.
pub fn filter(name: &str) -> Option<&'static Part> {
    FILTERS.iter().copied().find(|part| part.name == name)
}
