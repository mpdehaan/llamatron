// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The 1983 home console's envelope: sixteen steps of level, falling at its pace, once or again and again.

mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::synths;

pub(crate) use self::settings::ChipFallEnvelope;
pub(crate) use self::sound::*;
use super::pictures;
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::synth::text as synth_text;
use crate::{declared, Part};

/// How slowly the Chip fall falls, from 0, fastest, to its slowest, where it starts.
const SLOWEST_PACE: i64 = 15;

pub(crate) static PACE: Setting<WholeKind> = declared::bounded(
    spec::LEVEL_PACE,
    synth_text::MSG_PACE,
    (0, SLOWEST_PACE),
    synths::MSG_NUMBER_SHOWN,
)
.defaulting_to(SLOWEST_PACE);
pub(crate) static LOOP: Setting<FlagKind> = Setting::new(spec::LOOP, text::MSG_LOOP, FlagKind);

pub(crate) const PICTURES: PicturePlan = PicturePlan::Pictures(&[pictures::note(MovedBy::Every)]);

pub(crate) static CHIP_FALL: Part = Part {
    name: spec::CHIP_FALL,
    shown_name: text::MSG_CHIP_FALL_NAME,
    offers: super::OFFERS,
    unhooks: &[],
};
