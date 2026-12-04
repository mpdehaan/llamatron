// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tape: a reel-to-reel's saturation, its head bump and its top, at three speeds.

mod bump;
mod hiss;
mod magnetic;
pub mod names;
mod side;
mod sound;
pub mod texts;
mod wear;

use llamatron_strings::synths;

pub use self::side::TapeSample;
pub use self::sound::*;
use crate::parts::{Column, Control, Layout, LayoutItem, Offers, Part, Preset, Setting, KNOB_TOP};

pub static DRIVE: Setting = Setting {
    shown: Some(texts::MSG_DRIVE_SHOWN),
    ..Setting::percent(names::DRIVE, texts::MSG_DRIVE_LABEL, 50)
};
pub static SPEED: Setting = Setting {
    shown: Some(texts::MSG_SPEED_SHOWN),
    ..Setting::new(
        names::SPEED,
        texts::MSG_SPEED_LABEL,
        Control::named(
            &[names::IPS_7, names::IPS_15, names::IPS_30],
            texts::MSG_SPEED_NAMES,
        ),
        Preset::Text(names::IPS_15),
    )
};
pub static BUMP: Setting = Setting {
    shown: Some(texts::MSG_BUMP_SHOWN),
    ..Setting::percent(names::BUMP, texts::MSG_BUMP_LABEL, 50)
};
/// Whether a mono sound reaching the tape becomes stereo, its two tracks each with parts and noises of its own.
pub static STEREO: Setting = Setting {
    shown: Some(texts::MSG_STEREO_SHOWN),
    ..Setting::off(names::STEREO, texts::MSG_STEREO_LABEL)
};

const fn amount(key: &'static str, label: &'static str, shown: &'static str) -> Setting {
    Setting {
        shown: Some(shown),
        ..Setting::percent(key, label, 0)
    }
}

const fn movement(key: &'static str, label: &'static str, shown: &'static str) -> Setting {
    Setting {
        shown: Some(shown),
        ..Setting::new(
            key,
            label,
            Control::bounded(0, KNOB_TOP, synths::MSG_NUMBER_SHOWN),
            Preset::Whole(0),
        )
    }
}

pub static WOW: Setting = movement(names::WOW, texts::MSG_WOW_LABEL, texts::MSG_WOW_SHOWN);
pub static FLUTTER: Setting = movement(
    names::FLUTTER,
    texts::MSG_FLUTTER_LABEL,
    texts::MSG_FLUTTER_SHOWN,
);
pub static ASPERITY: Setting = Setting {
    shown: Some(texts::MSG_ASPERITY_SHOWN),
    ..Setting::percent(names::ASPERITY, texts::MSG_ASPERITY_LABEL, 25)
};
pub static HISS: Setting = amount(names::HISS, texts::MSG_HISS_LABEL, texts::MSG_HISS_SHOWN);
pub static WEAR: Setting = amount(names::WEAR, texts::MSG_WEAR_LABEL, texts::MSG_WEAR_SHOWN);
pub static DROPOUTS: Setting = amount(
    names::DROPOUTS,
    texts::MSG_DROPOUTS_LABEL,
    texts::MSG_DROPOUTS_SHOWN,
);

pub static TAPE: Part = Part {
    name: names::NAME,
    shown_name: texts::MSG_NAME_SHOWN,
    settings: &[
        &DRIVE, &SPEED, &BUMP, &STEREO, &WOW, &FLUTTER, &ASPERITY, &HISS, &WEAR, &DROPOUTS,
    ],
    layout: Layout::Columns(&[
        Column {
            heading: None,
            items: &[
                LayoutItem::Setting(&DRIVE),
                LayoutItem::Setting(&SPEED),
                LayoutItem::Setting(&BUMP),
                LayoutItem::Setting(&STEREO),
            ],
        },
        Column {
            heading: Some(texts::MSG_SERVICE_HEADING),
            items: &[
                LayoutItem::Setting(&WOW),
                LayoutItem::Setting(&FLUTTER),
                LayoutItem::Setting(&ASPERITY),
                LayoutItem::Setting(&HISS),
                LayoutItem::Setting(&WEAR),
                LayoutItem::Setting(&DROPOUTS),
            ],
        },
    ]),
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
