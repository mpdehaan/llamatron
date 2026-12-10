// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Wow & Flutter: the pitch of an unsteady tape machine.

pub mod constants;
mod settings;
mod sound;
pub mod text;

pub use self::settings::{TapeMachine, WowFlutterEffect};
pub use self::sound::*;
use crate::{Control, Layout, Offers, Part, Preset, Setting};

pub static MACHINE: Setting = Setting {
    shown: Some(text::MSG_MACHINE_SHOWN),
    ..Setting::new(
        constants::MACHINE,
        text::MSG_MACHINE_LABEL,
        Control::named(
            &[
                constants::STUDIO_REEL,
                constants::HOME_REEL,
                constants::CASSETTE,
                constants::PORTABLE,
            ],
            text::MSG_MACHINE_NAMES,
        ),
        Preset::Text(constants::CASSETTE),
    )
};
pub static WOW: Setting = Setting {
    shown: Some(text::MSG_WOW_SHOWN),
    ..Setting::percent(constants::WOW, text::MSG_WOW_LABEL, 50)
};
pub static FLUTTER: Setting = Setting {
    shown: Some(text::MSG_FLUTTER_SHOWN),
    ..Setting::percent(constants::FLUTTER, text::MSG_FLUTTER_LABEL, 30)
};
pub static UNEVEN: Setting = Setting {
    shown: Some(text::MSG_UNEVEN_SHOWN),
    ..Setting::percent(constants::UNEVEN, text::MSG_UNEVEN_LABEL, 50)
};
pub static DRIFT: Setting = Setting {
    shown: Some(text::MSG_DRIFT_SHOWN),
    ..Setting::percent(constants::DRIFT, text::MSG_DRIFT_LABEL, 30)
};
pub static SCRAPE: Setting = Setting {
    shown: Some(text::MSG_SCRAPE_SHOWN),
    ..Setting::percent(constants::SCRAPE, text::MSG_SCRAPE_LABEL, 30)
};
pub static CATCHES: Setting = Setting {
    shown: Some(text::MSG_CATCHES_SHOWN),
    ..Setting::percent(constants::CATCHES, text::MSG_CATCHES_LABEL, 30)
};
pub static STEREO: Setting = Setting {
    shown: Some(text::MSG_STEREO_SHOWN),
    ..Setting::on(constants::STEREO, text::MSG_STEREO_LABEL)
};

pub static WOW_FLUTTER: Part = Part {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    settings: &[&MACHINE, &WOW, &FLUTTER, &UNEVEN, &DRIFT, &SCRAPE, &CATCHES, &STEREO],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
