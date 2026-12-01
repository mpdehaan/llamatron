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

pub static TRIGGER: Setting = Setting::new(
    spec::TRIGGER,
    texts::MSG_TRIGGER,
    Control::choice(
        &[spec::TRIGGER, spec::GATE],
        &texts::MSG_VACTROL_TRIGGER_NAMES,
    ),
    Preset::Text(spec::TRIGGER),
);
pub static TRIGGER_TIME: Setting = Setting {
    read: Read::SecondsFromTenths,
    ..Setting::new(
        spec::TRIGGER_TIME,
        texts::MSG_TRIGGER_TIME,
        Control::gauge(5, 500, Unit::TenthMilliseconds),
        Preset::Whole(20),
    )
};
pub static RESPONSE: Setting = Setting::percent(spec::RESPONSE, texts::MSG_RESPONSE, 67);
pub static MEMORY: Setting = Setting::percent(spec::MEMORY, texts::MSG_MEMORY, 30);
pub static AGE: Setting = Setting::percent(spec::AGE, texts::MSG_AGE, 0);
pub static STABILITY: Setting = Setting::percent(spec::STABILITY, texts::MSG_STABILITY, 100);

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
