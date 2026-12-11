// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The ADSR: attack, hold, decay, sustain and release, each stage snappy, its attack curved from a swell to a punch.

mod settings;
mod sound;

use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

pub use self::settings::AdsrEnvelope;
pub use self::sound::*;
use super::{text, LONGEST_DECAY};
use crate::constants::spec;
use crate::{declared, Layout, MatrixOffers, Part};

/// The longest the ADSR holds full before its decay, in milliseconds, and where its Decay and Sustain start.
const LONGEST_HOLD: i64 = 2_000;
const STARTING_DECAY: i64 = 300;
const STARTING_SUSTAIN: i64 = 60;

pub static HOLD: SettingDeclaration<WholeKind> =
    declared::milliseconds(spec::HOLD, text::MSG_HOLD, (0, LONGEST_HOLD));
pub static DECAY: SettingDeclaration<WholeKind> =
    declared::milliseconds(spec::DECAY, text::MSG_DECAY, (0, LONGEST_DECAY))
        .defaulting_to(STARTING_DECAY);
pub static SNAP: SettingDeclaration<WholeKind> = declared::percent(spec::SNAP, text::MSG_SNAP, 0);
pub static SUSTAIN: SettingDeclaration<WholeKind> =
    declared::percent(spec::SUSTAIN, text::MSG_SUSTAIN, STARTING_SUSTAIN);

pub static ADSR: Part = Part {
    name: spec::ADSR,
    shown_name: text::MSG_ADSR_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[],
    offers: MatrixOffers::NOTHING,
    unhooks: &[],
};
