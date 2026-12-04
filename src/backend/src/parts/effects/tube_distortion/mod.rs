// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tube Distortion: one tube pushed hard, its bias from starved to overfed.

mod modes;
pub mod names;
mod sound;
pub mod texts;

pub use self::sound::*;
use crate::parts::{Column, Control, Layout, LayoutItem, Offers, Part, Preset, Setting};

pub static DRIVE: Setting = Setting {
    shown: Some(texts::MSG_DRIVE_SHOWN),
    ..Setting::percent(names::DRIVE, texts::MSG_DRIVE_LABEL, 50)
};
pub static RANGE: Setting = Setting {
    shown: Some(texts::MSG_RANGE_SHOWN),
    ..Setting::new(
        names::RANGE,
        texts::MSG_RANGE_LABEL,
        Control::named(
            &[names::NORMAL, names::BRIGHT, names::HOT],
            texts::MSG_RANGE_NAMES,
        ),
        Preset::Text(names::NORMAL),
    )
};
pub static TOP_CUT: Setting = Setting {
    shown: Some(texts::MSG_TOP_CUT_SHOWN),
    ..Setting::off(names::TOP_CUT, texts::MSG_TOP_CUT_LABEL)
};
pub static MODE: Setting = Setting {
    shown: Some(texts::MSG_MODE_SHOWN),
    ..Setting::new(
        names::MODE,
        texts::MSG_MODE_LABEL,
        Control::named(
            &[
                names::TRIODE,
                names::PENTODE,
                names::BREAKAWAY,
                names::RECTIFIER,
            ],
            texts::MSG_MODE_NAMES,
        ),
        Preset::Text(names::TRIODE),
    )
};
pub static BIAS: Setting = Setting {
    shown: Some(texts::MSG_BIAS_SHOWN),
    ..Setting::percent(names::BIAS, texts::MSG_BIAS_LABEL, 50)
};
pub static SAG: Setting = Setting {
    shown: Some(texts::MSG_SAG_SHOWN),
    ..Setting::percent(names::SAG, texts::MSG_SAG_LABEL, 50)
};

pub static TUBE_DISTORTION: Part = Part {
    name: names::NAME,
    shown_name: texts::MSG_NAME_SHOWN,
    settings: &[&DRIVE, &RANGE, &TOP_CUT, &MODE, &BIAS, &SAG],
    layout: Layout::Columns(&[
        Column {
            heading: None,
            items: &[
                LayoutItem::Setting(&DRIVE),
                LayoutItem::Setting(&RANGE),
                LayoutItem::Setting(&TOP_CUT),
            ],
        },
        Column {
            heading: Some(texts::MSG_TUBE_HEADING),
            items: &[
                LayoutItem::Setting(&MODE),
                LayoutItem::Setting(&BIAS),
                LayoutItem::Setting(&SAG),
            ],
        },
    ]),
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
