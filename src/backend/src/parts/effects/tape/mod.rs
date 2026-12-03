// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tape: a reel-to-reel's saturation, its head bump and its top, at three speeds.

mod bump;
mod magnetic;
pub mod names;
mod sound;
pub mod texts;

pub use self::sound::*;
use crate::parts::{Control, Layout, Offers, Part, Preset, Setting};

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

pub static TAPE: Part = Part {
    name: names::NAME,
    shown_name: texts::MSG_NAME_SHOWN,
    settings: &[&DRIVE, &SPEED, &BUMP],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
