// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tube Saturator: a hi-fi chain of transformers and tubes, for color and weight.

mod chain;
mod circuits;
mod iron;
pub mod names;
mod sound;
mod supply;
pub mod texts;

pub use self::sound::*;
use crate::parts::{Cell, Control, Layout, LayoutItem, Offers, Part, Preset, Row, Setting};

const STARTING_AMOUNT: i64 = 40;

const fn amount(key: &'static str, label: &'static str, shown: &'static str) -> Setting {
    Setting {
        shown: Some(shown),
        ..Setting::percent(key, label, STARTING_AMOUNT)
    }
}

pub static PENTODE: Setting = amount(
    names::PENTODE,
    texts::MSG_PENTODE_LABEL,
    texts::MSG_PENTODE_SHOWN,
);
pub static TRIODE: Setting = amount(
    names::TRIODE,
    texts::MSG_TRIODE_LABEL,
    texts::MSG_TRIODE_SHOWN,
);
pub static IRON: Setting = amount(names::IRON, texts::MSG_IRON_LABEL, texts::MSG_IRON_SHOWN);
pub static SATURATION_ON: Setting =
    Setting::off(names::SATURATION_ON, texts::MSG_SATURATION_ON_LABEL);
pub static SATURATION: Setting =
    Setting::percent(names::SATURATION, texts::MSG_SATURATION_LABEL, 50);
pub static TONE: Setting = Setting {
    shown: Some(texts::MSG_TONE_SHOWN),
    ..Setting::new(
        names::TONE,
        texts::MSG_TONE_LABEL,
        Control::named(
            &[names::LOW, names::FLAT, names::HIGH],
            texts::MSG_TONE_NAMES,
        ),
        Preset::Text(names::FLAT),
    )
};
pub static ALT_TUBE: Setting = Setting {
    shown: Some(texts::MSG_ALT_TUBE_SHOWN),
    ..Setting::off(names::ALT_TUBE, texts::MSG_ALT_TUBE_LABEL)
};
pub static AIR: Setting = Setting {
    shown: Some(texts::MSG_AIR_SHOWN),
    ..Setting::off(names::AIR, texts::MSG_AIR_LABEL)
};

pub static TUBE_SATURATOR: Part = Part {
    name: names::NAME,
    shown_name: texts::MSG_NAME_SHOWN,
    settings: &[
        &PENTODE,
        &TRIODE,
        &IRON,
        &SATURATION_ON,
        &SATURATION,
        &TONE,
        &ALT_TUBE,
        &AIR,
    ],
    layout: Layout::Items(&[
        LayoutItem::Setting(&PENTODE),
        LayoutItem::Setting(&TRIODE),
        LayoutItem::Setting(&IRON),
        LayoutItem::Row(Row {
            label: texts::MSG_SATURATION_LABEL,
            shown_label: texts::MSG_SATURATION_SHOWN,
            place: 1,
            cells: &[Cell::Setting(&SATURATION_ON), Cell::Setting(&SATURATION)],
        }),
        LayoutItem::Setting(&TONE),
        LayoutItem::Setting(&ALT_TUBE),
        LayoutItem::Setting(&AIR),
    ]),
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
