// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The vactrol: a lamp lighting a photoresistor, struck by a flash or lit while the key is held, its fall slowed by
//! the cell's memory and age.

mod settings;
mod sound;

use llamatron_core::editing::kinds::choice::Choice;
use llamatron_core::editing::kinds::whole::Whole;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

pub use self::settings::VactrolEnvelope;
pub use self::sound::*;
use super::text;
use crate::constants::spec;
use crate::synth::photocell::Lit;
use crate::{keys, Layout, Offers, Part, Unit};

/// A flash's length, in tenths of a millisecond, and where it starts; where the cell's Response, Memory and Stability
/// start, in percent.
const FLASH_TENTHS: (i64, i64) = (5, 500);
const STARTING_FLASH: i64 = 20;
const STARTING_RESPONSE: i64 = 67;
const STARTING_MEMORY: i64 = 30;
const STARTING_STABILITY: i64 = 100;

pub static TRIGGER: SettingDeclaration<Choice<Lit>> = SettingDeclaration::new(
    spec::TRIGGER,
    text::MSG_TRIGGER,
    Choice::named(text::MSG_VACTROL_TRIGGER_NAMES),
)
.starting(Lit::ByFlash);
pub static TRIGGER_TIME: SettingDeclaration<Whole> =
    keys::gauge(spec::TRIGGER_TIME, text::MSG_TRIGGER_TIME, FLASH_TENTHS, Unit::TenthMilliseconds)
        .starting(STARTING_FLASH);
pub static RESPONSE: SettingDeclaration<Whole> =
    keys::percent(spec::RESPONSE, text::MSG_RESPONSE, STARTING_RESPONSE);
pub static MEMORY: SettingDeclaration<Whole> =
    keys::percent(spec::MEMORY, text::MSG_MEMORY, STARTING_MEMORY);
pub static AGE: SettingDeclaration<Whole> = keys::percent(spec::AGE, text::MSG_AGE, 0);
pub static STABILITY: SettingDeclaration<Whole> =
    keys::percent(spec::STABILITY, text::MSG_STABILITY, STARTING_STABILITY);

pub static VACTROL: Part = Part {
    name: spec::VACTROL,
    shown_name: text::MSG_VACTROL_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
