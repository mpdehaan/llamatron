// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Pocket: the handheld chip's voices, a pulse of four duties with its sweep, a wave of its table, or its noise.

pub(crate) mod noise;
mod presets;
pub(crate) mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::editing::edited::SavedObjectAccess;
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::text::fill;
use llamatron_strings::{marks, synths};

use self::settings::WaveShape;
pub(crate) use self::sound::*;
use super::chip::{SweepDirection, DUTY, NOISE};
use super::pictures::{sound_entry, sweep};
use super::{
    built, no_techniques, text as shared, tuned, Aliasing, ChipChannel, GlideSupport,
    OscillatorCount, OscillatorEntry, Polyphony, Suitability, Tracking,
};
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::synth::sound::settings::MAX_VOICES;
use crate::{declared, MatrixOffers, Part};

/// The sweep's slowest pace, at whose zero it holds the pitch; its largest step, and the step it starts on.
const SLOWEST_SWEEP_PACE: i64 = 7;
const LARGEST_SWEEP_STEP: i64 = 7;
const STARTING_SWEEP_STEP: i64 = 3;

pub(crate) static CHIP_VOICE: Setting<ChoiceKind<ChipChannel>> = Setting::new(
    spec::CHIP_VOICE,
    text::MSG_CHIP_VOICE,
    ChoiceKind::named(text::MSG_POCKET_CHIP_VOICE_NAMES),
)
.defaulting_to(ChipChannel::Pulse);
pub(crate) static WAVE_SHAPE: Setting<ChoiceKind<WaveShape>> = Setting::new(
    spec::WAVE_SHAPE,
    text::MSG_WAVE_SHAPE,
    ChoiceKind::named(text::MSG_POCKET_WAVE_SHAPE_NAMES),
)
.defaulting_to(WaveShape::Triangle);
pub(crate) static SWEEP_PACE: Setting<WholeKind> = declared::bounded(
    spec::SWEEP_PACE,
    text::MSG_SWEEP_PACE,
    (0, SLOWEST_SWEEP_PACE),
    marks::MSG_PACE_SHOWN,
)
.formatted_as(Format::filled(marks::MSG_PACE_SHOWN, fill::NUMBER).with_zero(Some(spec::HELD)));
pub(crate) static SWEEP_DIRECTION: Setting<ChoiceKind<SweepDirection>> = Setting::new(
    spec::SWEEP_DIRECTION,
    text::MSG_SWEEP_DIRECTION,
    ChoiceKind::named(shared::MSG_SWEEP_DIRECTION_NAMES),
)
.defaulting_to(SweepDirection::Down);
pub(crate) static SWEEP_STEP: Setting<WholeKind> = declared::bounded(
    spec::SWEEP_STEP,
    text::MSG_SWEEP_STEP,
    (1, LARGEST_SWEEP_STEP),
    synths::MSG_NUMBER_SHOWN,
)
.defaulting_to(STARTING_SWEEP_STEP);

pub(crate) static POCKET: Part = Part {
    name: spec::POCKET,
    shown_name: text::MSG_POCKET_NAME,
    offers: MatrixOffers::NOTHING,
    unhooks: &[],
};

pub(crate) const ENTRY: OscillatorEntry = OscillatorEntry {
    name: POCKET.name,
    part: &POCKET,
    build: built::<settings::PocketOscillators>,
    tuning: tuned::<settings::PocketOscillators>,
    editor: SavedObjectAccess::of::<settings::PocketOscillators>(),
    plays: Polyphony::Voices(MAX_VOICES),
    count: OscillatorCount::One,
    range: Suitability::Any,
    suggested_range: |_| Some(0..=119),
    register_octaves: |_| 0,
    aliasing: Aliasing::Avoided,
    tracking: Tracking::Exact,
    glide: GlideSupport::Never,
    part_config: Some(&super::ONE_VOICE),
    presets: presets::PRESETS,
    pictures: PicturePlan::Pictures(&[
        sound_entry(MovedBy::Every, wave_drawn),
        sweep(MovedBy::EveryBut(const { &[DUTY.id(), WAVE_SHAPE.id(), NOISE.id()] }), sweep_drawn),
    ]),
    gain_decibels: 0.2,
    techniques: no_techniques,
};
