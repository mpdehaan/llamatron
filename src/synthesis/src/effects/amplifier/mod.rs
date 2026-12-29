// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Amplifier: a guitar amplifier from its circuit, its speaker and the microphone before it.

#[cfg(test)]
mod breakup;
mod cabinets;
mod constants;
#[cfg(test)]
mod control_tests;
mod controls;
mod microphone;
pub(crate) mod models;
mod pictures;
mod power_stage;
#[cfg(test)]
mod reference;
mod settings;
mod sound;
#[cfg(test)]
mod sound_tests;
#[cfg(test)]
mod strays;
mod supply;
mod text;
mod tone_filters;

use llamatron_core::data::Data;
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;

use self::cabinets::{SpeakerCabinet, CABINET_NAMES};
use self::models::{AmplifierModel, MODEL_NAMES};
pub(crate) use self::settings::AmplifierEffect;
pub(crate) use self::sound::GuitarAmplifier;
use crate::dsp::volts::InputVolts;
use crate::effects::{mix, CompiledEffect, EffectEntry, MadeFor};
use crate::{declared, MatrixOffers, FULL_PERCENT};

/// Where the amplifier's controls start, in percent: Gain, Bass drive, every other knob of its own, and the microphone's
/// place.
const STARTING_GAIN: i64 = 40;
const STARTING_BASS_DRIVE: i64 = 25;
const MIDDLE_OF_KNOB: i64 = 50;
const STARTING_PLACE: i64 = 30;

pub(crate) static MODEL: Setting<ChoiceKind<AmplifierModel>> =
    Setting::new(constants::MODEL, text::MSG_MODEL_LABEL, ChoiceKind::named(MODEL_NAMES))
        .defaulting_to(AmplifierModel::British)
        .short(text::MSG_MODEL_SHOWN);
pub(crate) static CABINET: Setting<ChoiceKind<SpeakerCabinet>> =
    Setting::new(constants::CABINET, text::MSG_CABINET_LABEL, ChoiceKind::named(CABINET_NAMES))
        .defaulting_to(SpeakerCabinet::ClosedVintage)
        .short(text::MSG_CABINET_SHOWN);
pub(crate) static GAIN: Setting<WholeKind> =
    declared::percent(constants::GAIN, text::MSG_GAIN_LABEL, STARTING_GAIN)
        .short(text::MSG_GAIN_SHOWN);
pub(crate) static BASS_DRIVE: Setting<WholeKind> =
    declared::percent(constants::BASS_DRIVE, text::MSG_BASS_DRIVE_LABEL, STARTING_BASS_DRIVE)
        .short(text::MSG_BASS_DRIVE_SHOWN);
pub(crate) static BASS: Setting<WholeKind> =
    declared::percent(constants::BASS, text::MSG_BASS_LABEL, MIDDLE_OF_KNOB)
        .short(text::MSG_BASS_SHOWN);
pub(crate) static MIDDLE: Setting<WholeKind> =
    declared::percent(constants::MIDDLE, text::MSG_MIDDLE_LABEL, MIDDLE_OF_KNOB)
        .short(text::MSG_MIDDLE_SHOWN);
pub(crate) static TREBLE: Setting<WholeKind> =
    declared::percent(constants::TREBLE, text::MSG_TREBLE_LABEL, MIDDLE_OF_KNOB)
        .short(text::MSG_TREBLE_SHOWN);
pub(crate) static PRESENCE: Setting<WholeKind> =
    declared::percent(constants::PRESENCE, text::MSG_PRESENCE_LABEL, MIDDLE_OF_KNOB)
        .short(text::MSG_PRESENCE_SHOWN);
pub(crate) static MASTER: Setting<WholeKind> =
    declared::percent(constants::MASTER, text::MSG_MASTER_LABEL, MIDDLE_OF_KNOB)
        .short(text::MSG_MASTER_SHOWN);
pub(crate) static MIC_POSITION: Setting<WholeKind> =
    declared::percent(constants::MIC_POSITION, text::MSG_MIC_POSITION_LABEL, STARTING_PLACE)
        .short(text::MSG_MIC_POSITION_SHOWN);
pub(crate) static MIX: Setting<WholeKind> = mix(FULL_PERCENT);

pub(crate) const ENTRY: EffectEntry = EffectEntry {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    offers: MatrixOffers::NOTHING,
    mix: Some(&MIX),
    editor: SavedObjectAccess::of::<AmplifierEffect>(),
    compiled,
    pictures: pictures::PLAN,
    gain_decibels: 0.0,
    made_for: Some(MadeFor::GuitarChords),
};

/// The Amplifier as a block plays it, for a sound that has no gain after its effects until its chain says which.
fn compiled(data: &Data, rate: f64) -> CompiledEffect {
    let effect = AmplifierEffect::from_data(data);
    CompiledEffect::Amplifier(Box::new(GuitarAmplifier::new(&effect, InputVolts::new(1.0), rate)))
}
