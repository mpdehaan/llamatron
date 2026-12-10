// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The AR: an attack and a release alone, the note falling at once, played by the ADSR's sound.

use super::adsr::Shape;
use super::two_stage::{TwoStageEnvelope, TwoStageKind};
use super::{text, ATTACK_CURVE};
use crate::constants::spec;
use crate::{Layout, Offers, Part, Setting};

/// The AR, as the two-stage envelope its object is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ar;

impl TwoStageKind for Ar {
    const NAME: &'static str = spec::AR;
    const SHAPE: Shape = Shape::Struck;
    const ATTACK: &'static Setting = &ATTACK;
    const RELEASE: &'static Setting = &RELEASE;
}

/// The AR's settings as an object.
pub type ArEnvelope = TwoStageEnvelope<Ar>;

pub static ATTACK: Setting = Setting::time(spec::ATTACK, text::MSG_ATTACK, 5);
pub static RELEASE: Setting = Setting::time(spec::RELEASE, text::MSG_RELEASE, 200);

pub static AR: Part = Part {
    name: spec::AR,
    shown_name: text::MSG_AR_NAME,
    settings: &[&ATTACK, &ATTACK_CURVE, &RELEASE],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
