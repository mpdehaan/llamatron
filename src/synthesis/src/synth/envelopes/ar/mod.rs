// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The AR: an attack and a release alone, the note falling at once, played by the ADSR's sound.

use super::adsr::EnvelopeStages;
use super::text;
use super::two_stage::{TwoStageEnvelope, TwoStageKind};
use crate::constants::spec;
use crate::{Layout, MatrixOffers, Part};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ar;

impl TwoStageKind for Ar {
    const NAME: &'static str = spec::AR;
    const SHAPE: EnvelopeStages = EnvelopeStages::Struck;
}

pub type ArEnvelope = TwoStageEnvelope<Ar>;

pub static AR: Part = Part {
    name: spec::AR,
    shown_name: text::MSG_AR_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[],
    offers: MatrixOffers::NOTHING,
    unhooks: &[],
};
