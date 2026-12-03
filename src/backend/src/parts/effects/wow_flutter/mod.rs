// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Wow & Flutter: the pitch of an unsteady tape machine.

pub mod names;
mod sound;
pub mod texts;

use llamatron_strings::synths;

pub use self::sound::*;
use crate::parts::{Control, Layout, Offers, Part, Preset, Setting, KNOB_TOP};

pub static MACHINE: Setting = Setting {
    shown: Some(texts::MSG_MACHINE_SHOWN),
    ..Setting::new(
        names::MACHINE,
        texts::MSG_MACHINE_LABEL,
        Control::named(
            &[
                names::STUDIO_REEL,
                names::HOME_REEL,
                names::CASSETTE,
                names::PORTABLE,
            ],
            texts::MSG_MACHINE_NAMES,
        ),
        Preset::Text(names::CASSETTE),
    )
};
pub static WOW: Setting = Setting {
    shown: Some(texts::MSG_WOW_SHOWN),
    ..Setting::new(
        names::WOW,
        texts::MSG_WOW_LABEL,
        Control::bounded(0, KNOB_TOP, synths::MSG_NUMBER_SHOWN),
        Preset::Whole(5),
    )
};
pub static FLUTTER: Setting = Setting {
    shown: Some(texts::MSG_FLUTTER_SHOWN),
    ..Setting::new(
        names::FLUTTER,
        texts::MSG_FLUTTER_LABEL,
        Control::bounded(0, KNOB_TOP, synths::MSG_NUMBER_SHOWN),
        Preset::Whole(3),
    )
};
pub static UNEVEN: Setting = Setting {
    shown: Some(texts::MSG_UNEVEN_SHOWN),
    ..Setting::new(
        names::UNEVEN,
        texts::MSG_UNEVEN_LABEL,
        Control::bounded(0, KNOB_TOP, synths::MSG_NUMBER_SHOWN),
        Preset::Whole(5),
    )
};
pub static DRIFT: Setting = Setting {
    shown: Some(texts::MSG_DRIFT_SHOWN),
    ..Setting::new(
        names::DRIFT,
        texts::MSG_DRIFT_LABEL,
        Control::bounded(0, KNOB_TOP, synths::MSG_NUMBER_SHOWN),
        Preset::Whole(3),
    )
};
pub static SCRAPE: Setting = Setting {
    shown: Some(texts::MSG_SCRAPE_SHOWN),
    ..Setting::new(
        names::SCRAPE,
        texts::MSG_SCRAPE_LABEL,
        Control::bounded(0, KNOB_TOP, synths::MSG_NUMBER_SHOWN),
        Preset::Whole(3),
    )
};
pub static CATCHES: Setting = Setting {
    shown: Some(texts::MSG_CATCHES_SHOWN),
    ..Setting::new(
        names::CATCHES,
        texts::MSG_CATCHES_LABEL,
        Control::bounded(0, KNOB_TOP, synths::MSG_NUMBER_SHOWN),
        Preset::Whole(3),
    )
};
pub static STEREO: Setting = Setting {
    shown: Some(texts::MSG_STEREO_SHOWN),
    ..Setting::on(names::STEREO, texts::MSG_STEREO_LABEL)
};

pub static WOW_FLUTTER: Part = Part {
    name: names::NAME,
    shown_name: texts::MSG_NAME_SHOWN,
    settings: &[
        &MACHINE, &WOW, &FLUTTER, &UNEVEN, &DRIFT, &SCRAPE, &CATCHES, &STEREO,
    ],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
