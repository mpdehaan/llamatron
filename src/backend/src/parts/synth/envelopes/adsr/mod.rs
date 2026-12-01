// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The ADSR: attack, hold, decay, sustain and release, each stage snappy, its attack curved from a swell to a punch.

mod sound;

use llamatron_names::spec;

pub use self::sound::*;
use super::{texts, ATTACK_CURVE};
use crate::parts::{Control, Layout, Offers, Part, Preset, Read, Setting, Unit};

pub static ATTACK: Setting = Setting::time(spec::ATTACK, texts::MSG_ATTACK, 5);
pub static HOLD: Setting = Setting {
    read: Read::Seconds,
    ..Setting::new(
        spec::HOLD,
        texts::MSG_HOLD,
        Control::gauge(0, 2000, Unit::Milliseconds),
        Preset::Whole(0),
    )
};
pub static DECAY: Setting = Setting::time(spec::DECAY, texts::MSG_DECAY, 300);
pub static SNAP: Setting = Setting::percent(spec::SNAP, texts::MSG_SNAP, 0);
pub static SUSTAIN: Setting = Setting::percent(spec::SUSTAIN, texts::MSG_SUSTAIN, 60);
pub static RELEASE: Setting = Setting::time(spec::RELEASE, texts::MSG_RELEASE, 200);

pub static ADSR: Part = Part {
    name: spec::ADSR,
    shown_name: texts::MSG_ADSR_NAME,
    settings: &[
        &ATTACK,
        &ATTACK_CURVE,
        &HOLD,
        &DECAY,
        &SNAP,
        &SUSTAIN,
        &RELEASE,
    ],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
