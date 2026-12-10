// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The 1983 home console's envelope: sixteen steps of level, falling at its pace, once or again and again.

mod settings;
mod sound;
pub mod text;

use llamatron_strings::synths;

pub use self::settings::ChipFallEnvelope;
pub use self::sound::*;
use crate::constants::spec;
use crate::{Control, Layout, Offers, Part, Preset, Setting};

pub static PACE: Setting = Setting::new(
    spec::LEVEL_PACE,
    text::MSG_PACE,
    Control::bounded(0, 15, synths::MSG_NUMBER_SHOWN),
    Preset::Whole(15),
);
pub static LOOP: Setting = Setting::off(spec::LOOP, text::MSG_LOOP);

pub static CHIP_FALL: Part = Part {
    name: spec::CHIP_FALL,
    shown_name: text::MSG_CHIP_FALL_NAME,
    settings: &[&PACE, &LOOP],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
