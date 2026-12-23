// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The ADSR: attack, hold, decay, sustain and release, each stage snappy, its attack curved from a swell to a punch.

mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;

pub use self::settings::AdsrEnvelope;
pub(crate) use self::sound::*;
use super::{pictures, text as shared, LONGEST_DECAY};
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::synth::text as synth_text;
use crate::{declared, Part};

/// The longest the ADSR holds full before its decay, in milliseconds, and where its Decay and Sustain start.
const LONGEST_HOLD: i64 = 2_000;
const STARTING_DECAY: i64 = 300;
const STARTING_SUSTAIN: i64 = 60;

pub(crate) static HOLD: Setting<WholeKind> =
    declared::milliseconds(spec::HOLD, synth_text::MSG_HOLD, (0, LONGEST_HOLD));
pub(crate) static DECAY: Setting<WholeKind> =
    declared::milliseconds(spec::DECAY, synth_text::MSG_DECAY, (0, LONGEST_DECAY))
        .defaulting_to(STARTING_DECAY);
pub(crate) static SNAP: Setting<WholeKind> = declared::percent(spec::SNAP, text::MSG_SNAP, 0);
pub(crate) static SUSTAIN: Setting<WholeKind> =
    declared::percent(spec::SUSTAIN, shared::MSG_SUSTAIN, STARTING_SUSTAIN);

pub(crate) const PICTURES: PicturePlan = PicturePlan::Pictures(&[pictures::note(MovedBy::Every)]);

pub static ADSR: Part =
    Part { name: spec::ADSR, shown_name: text::MSG_ADSR_NAME, offers: super::OFFERS, unhooks: &[] };
