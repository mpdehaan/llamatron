// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The 1983 home console's envelope: sixteen steps of level, falling at its pace, once or again and again.

mod settings;
mod sound;
pub mod text;

use llamatron_core::editing::kinds::flag::Flag;
use llamatron_core::editing::kinds::whole::Whole;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_strings::synths;

pub use self::settings::ChipFallEnvelope;
pub use self::sound::*;
use crate::constants::spec;
use crate::{keys, Layout, Offers, Part};

/// How slowly the Chip fall falls, from 0, fastest, to its slowest, where it starts.
const SLOWEST_PACE: i64 = 15;

pub static PACE: SettingDeclaration<Whole> =
    keys::bounded(spec::LEVEL_PACE, text::MSG_PACE, (0, SLOWEST_PACE), synths::MSG_NUMBER_SHOWN)
        .starting(SLOWEST_PACE);
pub static LOOP: SettingDeclaration<Flag> =
    SettingDeclaration::new(spec::LOOP, text::MSG_LOOP, Flag);

pub static CHIP_FALL: Part = Part {
    name: spec::CHIP_FALL,
    shown_name: text::MSG_CHIP_FALL_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
