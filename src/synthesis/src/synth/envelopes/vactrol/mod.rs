// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The vactrol: a lamp lighting a photoresistor, struck by a flash or lit while the key is held, its fall slowed by
//! the cell's memory and age.

mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;

pub(crate) use self::settings::VactrolEnvelope;
pub(crate) use self::sound::*;
use super::pictures;
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::synth::photocell::CellLighting;
use crate::synth::text as synth_text;
use crate::{declared, Part, Unit};

/// A flash's length, in tenths of a millisecond, and where it starts; where the cell's Response, Memory and Stability
/// start, in percent.
const FLASH_TENTHS: (i64, i64) = (5, 500);
const STARTING_FLASH: i64 = 20;
const STARTING_RESPONSE: i64 = 67;
const STARTING_MEMORY: i64 = 30;
const STARTING_STABILITY: i64 = 100;

pub(crate) static TRIGGER: Setting<ChoiceKind<CellLighting>> = Setting::new(
    spec::TRIGGER,
    synth_text::MSG_TRIGGER,
    ChoiceKind::named(text::MSG_VACTROL_TRIGGER_NAMES),
)
.defaulting_to(CellLighting::ByFlash);
pub(crate) static TRIGGER_TIME: Setting<WholeKind> = declared::gauge(
    spec::TRIGGER_TIME,
    synth_text::MSG_TRIGGER_TIME,
    FLASH_TENTHS,
    Unit::TenthMilliseconds,
)
.defaulting_to(STARTING_FLASH);
pub(crate) static RESPONSE: Setting<WholeKind> =
    declared::percent(spec::RESPONSE, synth_text::MSG_RESPONSE, STARTING_RESPONSE);
pub(crate) static MEMORY: Setting<WholeKind> =
    declared::percent(spec::MEMORY, synth_text::MSG_MEMORY, STARTING_MEMORY);
pub(crate) static AGE: Setting<WholeKind> = declared::percent(spec::AGE, synth_text::MSG_AGE, 0);
pub(crate) static STABILITY: Setting<WholeKind> =
    declared::percent(spec::STABILITY, synth_text::MSG_STABILITY, STARTING_STABILITY);

pub(crate) const PICTURES: PicturePlan = PicturePlan::Pictures(&[pictures::note(MovedBy::Every)]);

pub(crate) static VACTROL: Part = Part {
    name: spec::VACTROL,
    shown_name: text::MSG_VACTROL_NAME,
    offers: super::OFFERS,
    unhooks: &[],
};
