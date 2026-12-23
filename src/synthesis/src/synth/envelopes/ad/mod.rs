// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The AD: an attack and a decay alone, the note falling at once however long it is held, played by the ADSR's sound.

pub(crate) mod text;

use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;

use super::adsr::EnvelopeStages;
use super::two_stage::{TwoStageEnvelope, TwoStageKind};
use super::{pictures, LONGEST_STAGE, STARTING_FALL};
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::synth::text as synth_text;
use crate::{declared, Part};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ad;

impl TwoStageKind for Ad {
    const NAME: &'static str = spec::AD;
    const SHAPE: EnvelopeStages = EnvelopeStages::Struck;
    const FALL: &'static Setting<WholeKind> = &DECAY;
}

pub(crate) type AdEnvelope = TwoStageEnvelope<Ad>;

pub(crate) static DECAY: Setting<WholeKind> =
    declared::milliseconds(spec::DECAY, synth_text::MSG_DECAY, (0, LONGEST_STAGE))
        .defaulting_to(STARTING_FALL);

pub(crate) const PICTURES: PicturePlan = PicturePlan::Pictures(&[pictures::note(MovedBy::Every)]);

pub(crate) static AD: Part =
    Part { name: spec::AD, shown_name: text::MSG_AD_NAME, offers: super::OFFERS, unhooks: &[] };
