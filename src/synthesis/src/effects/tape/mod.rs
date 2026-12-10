// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tape: a reel-to-reel's saturation, its head bump and its top, at three speeds.

mod bump;
pub mod constants;
mod hiss;
mod magnetic;
mod settings;
mod side;
mod sound;
pub mod text;
mod wear;

pub use self::settings::{TapeEffect, TapeSpeed};
pub use self::side::TapeSample;
pub use self::sound::*;
use crate::{Column, Control, Layout, LayoutItem, Offers, Part, Preset, Setting};

pub static DRIVE: Setting = Setting {
    shown: Some(text::MSG_DRIVE_SHOWN),
    ..Setting::percent(constants::DRIVE, text::MSG_DRIVE_LABEL, 50)
};
pub static SPEED: Setting = Setting {
    shown: Some(text::MSG_SPEED_SHOWN),
    ..Setting::new(
        constants::SPEED,
        text::MSG_SPEED_LABEL,
        Control::named(
            &[constants::IPS_7, constants::IPS_15, constants::IPS_30],
            text::MSG_SPEED_NAMES,
        ),
        Preset::Text(constants::IPS_15),
    )
};
pub static BUMP: Setting = Setting {
    shown: Some(text::MSG_BUMP_SHOWN),
    ..Setting::percent(constants::BUMP, text::MSG_BUMP_LABEL, 50)
};
/// Whether a mono sound reaching the tape becomes stereo, its two tracks each with parts and noises of its own.
pub static STEREO: Setting = Setting {
    shown: Some(text::MSG_STEREO_SHOWN),
    ..Setting::off(constants::STEREO, text::MSG_STEREO_LABEL)
};

const fn amount(key: &'static str, label: &'static str, shown: &'static str) -> Setting {
    Setting { shown: Some(shown), ..Setting::percent(key, label, 0) }
}

const fn movement(key: &'static str, label: &'static str, shown: &'static str) -> Setting {
    Setting { shown: Some(shown), ..Setting::percent(key, label, 0) }
}

pub static WOW: Setting = movement(constants::WOW, text::MSG_WOW_LABEL, text::MSG_WOW_SHOWN);
pub static FLUTTER: Setting =
    movement(constants::FLUTTER, text::MSG_FLUTTER_LABEL, text::MSG_FLUTTER_SHOWN);
pub static ASPERITY: Setting = Setting {
    shown: Some(text::MSG_ASPERITY_SHOWN),
    ..Setting::percent(constants::ASPERITY, text::MSG_ASPERITY_LABEL, 25)
};
pub static HISS: Setting = amount(constants::HISS, text::MSG_HISS_LABEL, text::MSG_HISS_SHOWN);
pub static WEAR: Setting = amount(constants::WEAR, text::MSG_WEAR_LABEL, text::MSG_WEAR_SHOWN);
pub static DROPOUTS: Setting =
    amount(constants::DROPOUTS, text::MSG_DROPOUTS_LABEL, text::MSG_DROPOUTS_SHOWN);

pub static TAPE: Part = Part {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    settings: &[&DRIVE, &SPEED, &BUMP, &STEREO, &WOW, &FLUTTER, &ASPERITY, &HISS, &WEAR, &DROPOUTS],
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
            heading: Some(text::MSG_SERVICE_HEADING),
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
