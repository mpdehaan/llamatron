// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The ASR: an attack to full, held while the key is, then its release, played by the ADSR's sound.

pub(crate) mod text;

use super::adsr::EnvelopeStages;
use super::two_stage::{TwoStageEnvelope, TwoStageKind};
use crate::constants::spec;
use crate::{MatrixOffers, Part};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Asr;

impl TwoStageKind for Asr {
    const NAME: &'static str = spec::ASR;
    const SHAPE: EnvelopeStages = EnvelopeStages::Held;
}

pub(crate) type AsrEnvelope = TwoStageEnvelope<Asr>;

pub(crate) static ASR: Part = Part {
    name: spec::ASR,
    shown_name: text::MSG_ASR_NAME,
    offers: MatrixOffers::NOTHING,
    unhooks: &[],
};
