// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The vactrol: a lamp lighting a photoresistor, struck by a flash or lit while the key is held, its fall slowed by
//! the cell's memory and age.

mod sound;

use llamatron_names::spec;

pub use self::sound::*;
use super::texts;
use crate::parts::{
    Condition, Control, Layout, LayoutItem, Offers, Part, Preset, Read, Setting, Unit,
};

pub static TRIGGER: Setting = Setting {
    key: spec::TRIGGER,
    label: texts::MSG_TRIGGER,
    shown: None,
    control: Control::Choice {
        choices: &[spec::TRIGGER, spec::GATE],
        names: &texts::MSG_VACTROL_TRIGGER_NAMES,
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

pub static VACTROL: Part = Part {
    name: spec::VACTROL,
    shown_name: texts::MSG_VACTROL_NAME,
    settings: &[
        &TRIGGER,
        &TRIGGER_TIME,
        &RESPONSE,
        &MEMORY,
        &AGE,
        &STABILITY,
    ],
    layout: Layout::Items(&[
        LayoutItem::Setting(&TRIGGER),
        // A flash's length acts only while a flash lights the cell.
        LayoutItem::When(Condition::Is(spec::TRIGGER, spec::TRIGGER), &TRIGGER_TIME),
        LayoutItem::Setting(&RESPONSE),
        LayoutItem::Setting(&MEMORY),
        LayoutItem::Setting(&AGE),
        LayoutItem::Setting(&STABILITY),
    ]),
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
