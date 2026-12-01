// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The SID chip's own ADSR: its sixteen rates of each stage and its sixteen sustain levels.

mod sound;

use llamatron_names::spec;
use llamatron_strings::marks;

pub use self::sound::*;
use super::texts;
use crate::parts::{Control, Layout, Offers, Part, Preset, Setting};

pub static ATTACK: Setting = Setting::new(
    spec::ATTACK,
    texts::MSG_ATTACK,
    Control::SidTime {
        highest: 15,
        times: 1,
    },
    Preset::Whole(0),
);
pub static DECAY: Setting = Setting::new(
    spec::DECAY,
    texts::MSG_DECAY,
    Control::SidTime {
        highest: 15,
        times: 3,
    },
    Preset::Whole(9),
);
pub static SUSTAIN: Setting = Setting::new(
    spec::SUSTAIN,
    texts::MSG_SUSTAIN,
    Control::bounded(0, 15, marks::MSG_LEVEL_SHOWN),
    Preset::Whole(10),
);
pub static RELEASE: Setting = Setting::new(
    spec::RELEASE,
    texts::MSG_RELEASE,
    Control::SidTime {
        highest: 15,
        times: 3,
    },
    Preset::Whole(9),
);

pub static SID_ADSR: Part = Part {
    name: spec::SID_ADSR,
    shown_name: texts::MSG_SID_ADSR_NAME,
    settings: &[&ATTACK, &DECAY, &SUSTAIN, &RELEASE],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
