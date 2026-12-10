// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The ASR: an attack to full, held while the key is, then its release, played by the ADSR's sound.

use super::adsr::Shape;
use super::two_stage::{TwoStageEnvelope, TwoStageKind};
use super::{text, ATTACK_CURVE};
use crate::constants::spec;
use crate::{Layout, Offers, Part, Setting};

/// The ASR, as the two-stage envelope its object is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Asr;

impl TwoStageKind for Asr {
    const NAME: &'static str = spec::ASR;
    const SHAPE: Shape = Shape::Held;
    const ATTACK: &'static Setting = &ATTACK;
    const RELEASE: &'static Setting = &RELEASE;
}

/// The ASR's settings as an object.
pub type AsrEnvelope = TwoStageEnvelope<Asr>;

pub static ATTACK: Setting = Setting::time(spec::ATTACK, text::MSG_ATTACK, 5);
pub static RELEASE: Setting = Setting::time(spec::RELEASE, text::MSG_RELEASE, 200);

pub static ASR: Part = Part {
    name: spec::ASR,
    shown_name: text::MSG_ASR_NAME,
    settings: &[&ATTACK, &ATTACK_CURVE, &RELEASE],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
