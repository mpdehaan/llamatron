// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Rotary: a speaker cabinet with a turning horn and a turning drum, heard by two microphones.

pub mod names;
mod sound;
pub mod texts;

use llamatron_strings::{marks, synths};

pub use self::sound::*;
use crate::parts::{
    Condition, Control, Layout, LayoutItem, Offers, Part, Preset, Setting, KNOB_TOP,
};

const OFFERED_CC: i64 = 1;

pub static SPEED: Setting = Setting {
    shown: Some(texts::MSG_SPEED_SHOWN),
    ..Setting::new(
        names::SPEED,
        texts::MSG_SPEED_LABEL,
        Control::named(
            &[names::STOP, names::SLOW, names::FAST],
            texts::MSG_SPEED_NAMES,
        ),
        Preset::Text(names::SLOW),
    )
};
pub static SPEED_CC: Setting = Setting {
    shown: Some(texts::MSG_SPEED_CC_SHOWN),
    ..Setting::new(
        names::SPEED_CC,
        texts::MSG_SPEED_CC_LABEL,
        Control::OptionalCc {
            offered: OFFERED_CC,
        },
        Preset::Whole(0),
    )
};
pub static CC_AT_ZERO: Setting = Setting {
    shown: Some(texts::MSG_CC_AT_ZERO_SHOWN),
    ..Setting::new(
        names::CC_AT_ZERO,
        texts::MSG_CC_AT_ZERO_LABEL,
        Control::named(&[names::SLOW, names::STOP], texts::MSG_SPEED_NAMES),
        Preset::Text(names::SLOW),
    )
};
pub static VOLUME: Setting = Setting {
    shown: Some(texts::MSG_VOLUME_SHOWN),
    ..Setting::new(
        names::VOLUME,
        texts::MSG_VOLUME_LABEL,
        Control::bounded(0, KNOB_TOP, synths::MSG_NUMBER_SHOWN),
        Preset::Whole(2),
    )
};
pub static DISTANCE: Setting = Setting {
    shown: Some(texts::MSG_DISTANCE_SHOWN),
    ..Setting::new(
        names::DISTANCE,
        texts::MSG_DISTANCE_LABEL,
        Control::bounded(0, KNOB_TOP, synths::MSG_NUMBER_SHOWN),
        Preset::Whole(4),
    )
};
pub static WIDTH: Setting = Setting {
    shown: Some(texts::MSG_WIDTH_SHOWN),
    ..Setting::new(
        names::WIDTH,
        texts::MSG_WIDTH_LABEL,
        Control::bounded(0, KNOB_TOP, synths::MSG_NUMBER_SHOWN),
        Preset::Whole(7),
    )
};
pub static BALANCE: Setting = Setting {
    shown: Some(texts::MSG_BALANCE_SHOWN),
    ..Setting::new(
        names::BALANCE,
        texts::MSG_BALANCE_LABEL,
        Control::bounded(-KNOB_TOP, KNOB_TOP, marks::MSG_SIGNED_NUMBER_SHOWN),
        Preset::Whole(0),
    )
};

const WHILE_CC: Condition = Condition::IsSet(names::SPEED_CC);

pub static ROTARY: Part = Part {
    name: names::NAME,
    shown_name: texts::MSG_NAME_SHOWN,
    settings: &[
        &SPEED,
        &SPEED_CC,
        &CC_AT_ZERO,
        &VOLUME,
        &DISTANCE,
        &WIDTH,
        &BALANCE,
    ],
    layout: Layout::Items(&[
        LayoutItem::LockedWhile(WHILE_CC, &SPEED),
        LayoutItem::Setting(&SPEED_CC),
        LayoutItem::When(WHILE_CC, &CC_AT_ZERO),
        LayoutItem::Setting(&VOLUME),
        LayoutItem::Setting(&DISTANCE),
        LayoutItem::Setting(&WIDTH),
        LayoutItem::Setting(&BALANCE),
    ]),
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
