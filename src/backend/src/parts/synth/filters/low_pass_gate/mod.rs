// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The low-pass gate: one photoresistor that sets both loudness and cutoff, lit by a lamp, so that a note closes as it
//! fades; lit by a flash, the key, or an envelope, and fed the oscillators, a ping or both.

mod sound;

use llamatron_names::spec;

pub use self::sound::*;
use super::texts;
use crate::parts::{Condition, Control, Layout, LayoutItem, Part, Preset, Read, Setting, Unit};

pub static TRIGGER: Setting = Setting {
    key: spec::TRIGGER,
    label: texts::MSG_TRIGGER,
    shown: None,
    control: Control::Choice {
        choices: &[
            spec::TRIGGER,
            spec::GATE,
            spec::ENV1,
            spec::ENV2,
            spec::ENV3,
        ],
        names: &texts::MSG_TRIGGERS,
    },
    default: Preset::Text(spec::TRIGGER),
    read: Read::AsWritten,
};
pub static TRIGGER_TIME: Setting = Setting {
    key: spec::TRIGGER_TIME,
    label: texts::MSG_TRIGGER_TIME,
    shown: None,
    control: Control::Gauge {
        lowest: 5,
        highest: 500,
        unit: Unit::TenthMilliseconds,
    },
    default: Preset::Whole(20),
    read: Read::SecondsFromTenths,
};
pub static GATE_MODE: Setting = Setting {
    key: spec::GATE_MODE,
    label: texts::MSG_MODE,
    shown: None,
    control: Control::Choice {
        choices: &[spec::LOWPASS, spec::BOTH],
        names: &texts::MSG_GATE_MODES,
    },
    default: Preset::Text(spec::BOTH),
    read: Read::AsWritten,
};
pub static SIGNAL: Setting = Setting {
    key: spec::SIGNAL,
    label: texts::MSG_SIGNAL,
    shown: None,
    control: Control::Choice {
        choices: &[spec::OSCILLATOR, spec::PING, spec::BOTH],
        names: &texts::MSG_SIGNALS,
    },
    default: Preset::Text(spec::OSCILLATOR),
    read: Read::AsWritten,
};
pub static PING_TIME: Setting = Setting {
    key: spec::PING_TIME,
    label: texts::MSG_PING_TIME,
    shown: None,
    control: Control::Gauge {
        lowest: 5,
        highest: 200,
        unit: Unit::TenthMilliseconds,
    },
    default: Preset::Whole(10),
    read: Read::SecondsFromTenths,
};
pub static GATE_RESONANCE: Setting = Setting {
    key: spec::RESONANCE,
    label: texts::MSG_RESONANCE,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(0),
    read: Read::Fraction,
};
pub static OPEN: Setting = Setting {
    key: spec::OPEN,
    label: texts::MSG_OPEN,
    shown: None,
    control: Control::Gauge {
        lowest: 100,
        highest: 16000,
        unit: Unit::Hertz,
    },
    default: Preset::Whole(7000),
    read: Read::AsWritten,
};
pub static GATE_KEY_TRACK: Setting = Setting {
    key: spec::KEY_TRACK,
    label: texts::MSG_KEY_TRACK,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(0),
    read: Read::Fraction,
};
pub static RESPONSE: Setting = Setting {
    key: spec::RESPONSE,
    label: texts::MSG_RESPONSE,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(67),
    read: Read::Fraction,
};
pub static MEMORY: Setting = Setting {
    key: spec::MEMORY,
    label: texts::MSG_MEMORY,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(30),
    read: Read::Fraction,
};
pub static AGE: Setting = Setting {
    key: spec::AGE,
    label: texts::MSG_AGE,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(0),
    read: Read::Fraction,
};
pub static STABILITY: Setting = Setting {
    key: spec::STABILITY,
    label: texts::MSG_STABILITY,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(100),
    read: Read::Fraction,
};

pub static LOW_PASS_GATE: Part = Part {
    name: spec::LOW_PASS_GATE,
    shown_name: texts::MSG_LOW_PASS_GATE_NAME,
    settings: &[
        &TRIGGER,
        &TRIGGER_TIME,
        &GATE_MODE,
        &SIGNAL,
        &PING_TIME,
        &GATE_RESONANCE,
        &OPEN,
        &GATE_KEY_TRACK,
        &RESPONSE,
        &MEMORY,
        &AGE,
        &STABILITY,
    ],
    layout: Layout::Items(&[
        LayoutItem::Setting(&TRIGGER),
        // A flash's length acts only while a flash lights the gate.
        LayoutItem::When(Condition::Is(spec::TRIGGER, spec::TRIGGER), &TRIGGER_TIME),
        LayoutItem::Setting(&GATE_MODE),
        LayoutItem::Setting(&SIGNAL),
        // A ping's length acts only while a ping is in the Signal.
        LayoutItem::When(Condition::IsNot(spec::SIGNAL, spec::OSCILLATOR), &PING_TIME),
        LayoutItem::Setting(&GATE_RESONANCE),
        LayoutItem::Setting(&OPEN),
        LayoutItem::Setting(&GATE_KEY_TRACK),
        LayoutItem::Setting(&RESPONSE),
        LayoutItem::Setting(&MEMORY),
        LayoutItem::Setting(&AGE),
        LayoutItem::Setting(&STABILITY),
    ]),
    starts_on: &[],
    changes: &[],
};
