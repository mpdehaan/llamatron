// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Program EQ: a passive program equalizer, its low section a boost and a cut at one frequency and its high
//! section a peaking boost with a bandwidth and a shelf cut at a frequency of its own, its knobs from 0 to 10, and a
//! make-up stage after the network that colors gently.

mod adaptors;
pub(crate) mod constants;
mod network;
mod pictures;
mod settings;
mod sound;
mod steps;
#[cfg(test)]
mod tests;
pub mod text;

use llamatron_core::data::Data;
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::listed_number::ListedNumberKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;

pub(crate) use self::settings::ProgramEqEffect;
pub(crate) use self::sound::*;
use self::steps::{HIGH_STEPS, LOW_STEPS, SHELF_STEPS};
use crate::effects::knobs::Knob;
use crate::effects::{mix, text as shared, CompiledEffect, EffectEntry};
use crate::{declared, MatrixOffers, FULL_PERCENT};

/// The place the bandwidth starts on, its middle.
const BANDWIDTH_MIDDLE: i64 = FULL_PERCENT / 2;

pub(crate) static LOW_FREQ: Setting<ListedNumberKind> =
    LOW_STEPS.key(constants::LOW_FREQ, text::MSG_LOW_FREQ_LABEL).short(shared::MSG_FREQ_SHOWN);
pub(crate) static LOW_BOOST: Setting<WholeKind> =
    declared::percent(constants::LOW_BOOST, text::MSG_LOW_BOOST_LABEL, 0)
        .short(text::MSG_BOOST_SHOWN);
pub(crate) static LOW_ATTEN: Setting<WholeKind> =
    declared::percent(constants::LOW_ATTEN, text::MSG_LOW_ATTEN_LABEL, 0)
        .short(text::MSG_ATTEN_SHOWN);
pub(crate) static HIGH_FREQ: Setting<ListedNumberKind> =
    HIGH_STEPS.key(constants::HIGH_FREQ, text::MSG_HIGH_FREQ_LABEL).short(shared::MSG_FREQ_SHOWN);
pub(crate) static HIGH_BOOST: Setting<WholeKind> =
    declared::percent(constants::HIGH_BOOST, text::MSG_HIGH_BOOST_LABEL, 0)
        .short(text::MSG_BOOST_SHOWN);
pub(crate) static BANDWIDTH: Setting<WholeKind> =
    declared::percent(constants::BANDWIDTH, text::MSG_BANDWIDTH_LABEL, BANDWIDTH_MIDDLE)
        .short(text::MSG_BANDWIDTH_SHOWN);
pub(crate) static HIGH_ATTEN: Setting<WholeKind> =
    declared::percent(constants::HIGH_ATTEN, text::MSG_HIGH_ATTEN_LABEL, 0)
        .short(text::MSG_ATTEN_SHOWN);
pub(crate) static SHELF: Setting<ListedNumberKind> =
    SHELF_STEPS.key(constants::SHELF, text::MSG_SHELF_LABEL).short(text::MSG_SHELF_SHOWN);
pub(crate) static MIX: Setting<WholeKind> = mix(FULL_PERCENT);

pub(crate) const ENTRY: EffectEntry = EffectEntry {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    offers: MatrixOffers {
        sources: &[],
        destinations: &[
            Knob::LowFreq.offer(),
            Knob::LowBoost.offer(),
            Knob::LowAtten.offer(),
            Knob::HighFreq.offer(),
            Knob::HighBoost.offer(),
            Knob::Bandwidth.offer(),
            Knob::HighAtten.offer(),
            Knob::Shelf.offer(),
        ],
    },
    mix: Some(&MIX),
    editor: SavedObjectAccess::of::<ProgramEqEffect>(),
    compiled,
    pictures: pictures::PLAN,
    gain_decibels: 0.3,
    made_for: None,
};

fn compiled(data: &Data, rate: f64) -> CompiledEffect {
    CompiledEffect::ProgramEq(Box::new(ProgramEq::compiled(
        &ProgramEqEffect::from_data(data),
        rate,
    )))
}
