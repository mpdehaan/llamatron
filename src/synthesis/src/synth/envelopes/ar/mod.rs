// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The AR: an attack to full, held while the key is, then its release, played by the ADSR's sound.

pub(crate) mod text;

use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;

use super::adsr::EnvelopeStages;
use super::two_stage::{TwoStageEnvelope, TwoStageKind};
use super::{pictures, RELEASE};
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::Part;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ar;

impl TwoStageKind for Ar {
    const NAME: &'static str = spec::AR;
    const SHAPE: EnvelopeStages = EnvelopeStages::Held;
    const FALL: &'static Setting<WholeKind> = &RELEASE;
}

pub(crate) type ArEnvelope = TwoStageEnvelope<Ar>;

pub(crate) const PICTURES: PicturePlan = PicturePlan::Pictures(&[pictures::note(MovedBy::Every)]);

pub(crate) static AR: Part =
    Part { name: spec::AR, shown_name: text::MSG_AR_NAME, offers: super::OFFERS, unhooks: &[] };
