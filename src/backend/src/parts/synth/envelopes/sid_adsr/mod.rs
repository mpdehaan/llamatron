// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The SID chip's own ADSR: its sixteen rates of each stage and its sixteen sustain levels.

mod sound;

use llamatron_names::spec;
use llamatron_strings::marks;

pub use self::sound::*;
use super::texts;
use crate::parts::{Control, Layout, Offers, Part, Preset, Read, Setting};

pub static ATTACK: Setting = Setting {
    key: spec::ATTACK,
    label: texts::MSG_ATTACK,
    shown: None,
    control: Control::SidTime {
        highest: 15,
        times: 1,
    },
    default: Preset::Whole(0),
    read: Read::AsWritten,
};
pub static DECAY: Setting = Setting {
    key: spec::DECAY,
    label: texts::MSG_DECAY,
    shown: None,
    control: Control::SidTime {
        highest: 15,
        times: 3,
    },
    default: Preset::Whole(9),
    read: Read::AsWritten,
};
pub static SUSTAIN: Setting = Setting {
    key: spec::SUSTAIN,
    label: texts::MSG_SUSTAIN,
    shown: None,
    control: Control::Bounded {
        lowest: 0,
        highest: 15,
        unit: marks::MSG_LEVEL_SHOWN,
        zero: None,
    },
    default: Preset::Whole(10),
    read: Read::AsWritten,
};
pub static RELEASE: Setting = Setting {
    key: spec::RELEASE,
    label: texts::MSG_RELEASE,
    shown: None,
    control: Control::SidTime {
        highest: 15,
        times: 3,
    },
    default: Preset::Whole(9),
    read: Read::AsWritten,
};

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
