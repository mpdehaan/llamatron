// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tape Saturator: tape's soft saturation and tone, with none of its movement or hiss.

pub mod names;
mod sound;
pub mod texts;

use llamatron_strings::{marks, synths};

pub use self::sound::*;
use crate::parts::{Control, Layout, Offers, Part, Preset, Setting, Unit, KNOB_TOP};

const MOST_SOFT_TOP: i64 = 15;
/// In tenths of a decibel.
const MOST_BUMP: i64 = 30;
const LOWEST_BUMP_HERTZ: i64 = 40;
const HIGHEST_BUMP_HERTZ: i64 = 90;

pub static DRIVE: Setting = Setting {
    shown: Some(texts::MSG_DRIVE_SHOWN),
    ..Setting::percent(names::DRIVE, texts::MSG_DRIVE_LABEL, 40)
};
pub static SOFT_TOP: Setting = Setting {
    shown: Some(texts::MSG_SOFT_TOP_SHOWN),
    ..Setting::new(
        names::SOFT_TOP,
        texts::MSG_SOFT_TOP_LABEL,
        Control::bounded(0, MOST_SOFT_TOP, synths::MSG_DB_SHOWN),
        Preset::Whole(6),
    )
};
pub static BUMP: Setting = Setting {
    shown: Some(texts::MSG_BUMP_SHOWN),
    ..Setting::new(
        names::BUMP,
        texts::MSG_BUMP_LABEL,
        Control::gauge(0, MOST_BUMP, Unit::TenthDecibels),
        Preset::Whole(15),
    )
};
pub static BUMP_HERTZ: Setting = Setting {
    shown: Some(texts::MSG_BUMP_HERTZ_SHOWN),
    ..Setting::new(
        names::BUMP_HERTZ,
        texts::MSG_BUMP_HERTZ_LABEL,
        Control::gauge(LOWEST_BUMP_HERTZ, HIGHEST_BUMP_HERTZ, Unit::Hertz),
        Preset::Whole(60),
    )
};
pub static GLUE: Setting = Setting {
    shown: Some(texts::MSG_GLUE_SHOWN),
    ..Setting::percent(names::GLUE, texts::MSG_GLUE_LABEL, 25)
};
pub static BIAS: Setting = Setting {
    shown: Some(texts::MSG_BIAS_SHOWN),
    ..Setting::new(
        names::BIAS,
        texts::MSG_BIAS_LABEL,
        Control::bounded(-KNOB_TOP, KNOB_TOP, marks::MSG_SIGNED_NUMBER_SHOWN),
        Preset::Whole(0),
    )
};

pub static TAPE_SATURATOR: Part = Part {
    name: names::NAME,
    shown_name: texts::MSG_NAME_SHOWN,
    settings: &[&DRIVE, &SOFT_TOP, &BUMP, &BUMP_HERTZ, &GLUE, &BIAS],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
