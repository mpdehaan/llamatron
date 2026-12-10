// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The AR: an attack and a release alone, the note falling at once, played by the ADSR's sound.

use super::adsr::Shape;
use super::text;
use super::two_stage::{TwoStageEnvelope, TwoStageKind};
use crate::constants::spec;
use crate::{Layout, Offers, Part};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ar;

impl TwoStageKind for Ar {
    const NAME: &'static str = spec::AR;
    const SHAPE: Shape = Shape::Struck;
}

pub type ArEnvelope = TwoStageEnvelope<Ar>;

pub static AR: Part = Part {
    name: spec::AR,
    shown_name: text::MSG_AR_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
