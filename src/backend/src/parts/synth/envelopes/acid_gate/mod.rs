// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The acid gate: the acid bass's envelopes, its accent swelling the amp and sweeping the filter through a capacitor;
//! on its Modded circuit the classic modifications' sweep, decays and soft attack are its own.

mod sound;

use llamatron_names::{spec, words};

pub use self::sound::*;
use super::texts;
use crate::parts::{
    Condition, Control, Layout, LayoutItem, Offers, Part, Preset, Read, Setting, Unit,
};

pub static CIRCUIT: Setting = Setting {
    key: words::CIRCUIT,
    label: texts::MSG_CIRCUIT,
    shown: None,
    control: Control::Choice {
        choices: &[spec::STOCK, words::MODDED],
        names: &texts::MSG_ACID_GATE_CIRCUIT_NAMES,
    },
    default: Preset::Text(spec::STOCK),
    read: Read::AsWritten,
};
pub static ACCENT: Setting = Setting {
    key: spec::ACCENT,
    label: texts::MSG_ACCENT,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(60),
    read: Read::Fraction,
};
pub static ACCENT_THRESHOLD: Setting = Setting {
    key: spec::ACCENT_THRESHOLD,
    label: texts::MSG_ACCENT_THRESHOLD,
    shown: None,
    control: Control::Bounded {
        lowest: 1,
        highest: 127,
        unit: texts::MSG_ACID_GATE_ACCENT_THRESHOLD_UNIT,
        zero: None,
    },
    default: Preset::Whole(110),
    read: Read::AsWritten,
};
pub static ACCENT_SWEEP: Setting = Setting {
    key: spec::ACCENT_SWEEP,
    label: texts::MSG_ACCENT_SWEEP,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(50),
    read: Read::Fraction,
};
pub static ACCENT_DECAY: Setting = Setting {
    key: spec::ACCENT_DECAY,
    label: texts::MSG_ACCENT_DECAY,
    shown: None,
    control: Control::Gauge {
        lowest: 30,
        highest: 1000,
        unit: Unit::Milliseconds,
    },
    default: Preset::Whole(200),
    read: Read::Seconds,
};
pub static AMP_DECAY: Setting = Setting {
    key: spec::AMP_DECAY,
    label: texts::MSG_AMP_DECAY,
    shown: None,
    control: Control::Gauge {
        lowest: 200,
        highest: 8000,
        unit: Unit::Milliseconds,
    },
    default: Preset::Whole(1500),
    read: Read::Seconds,
};
pub static SOFT_ATTACK: Setting = Setting {
    key: spec::SOFT_ATTACK,
    label: texts::MSG_SOFT_ATTACK,
    shown: None,
    control: Control::Gauge {
        lowest: 3,
        highest: 300,
        unit: Unit::TenthMilliseconds,
    },
    default: Preset::Whole(30),
    read: Read::SecondsFromTenths,
};

pub static ACID_GATE: Part = Part {
    name: spec::ACID_GATE,
    shown_name: texts::MSG_ACID_GATE_NAME,
    settings: &[
        &CIRCUIT,
        &ACCENT,
        &ACCENT_THRESHOLD,
        &ACCENT_SWEEP,
        &ACCENT_DECAY,
        &AMP_DECAY,
        &SOFT_ATTACK,
    ],
    layout: Layout::Items(&[
        LayoutItem::Setting(&CIRCUIT),
        LayoutItem::Setting(&ACCENT),
        LayoutItem::Setting(&ACCENT_THRESHOLD),
        // The classic modifications show only on the Modded circuit; on Stock the circuit's own values play.
        LayoutItem::When(Condition::Is(words::CIRCUIT, words::MODDED), &ACCENT_SWEEP),
        LayoutItem::When(Condition::Is(words::CIRCUIT, words::MODDED), &ACCENT_DECAY),
        LayoutItem::When(Condition::Is(words::CIRCUIT, words::MODDED), &AMP_DECAY),
        LayoutItem::When(Condition::Is(words::CIRCUIT, words::MODDED), &SOFT_ATTACK),
    ]),
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
