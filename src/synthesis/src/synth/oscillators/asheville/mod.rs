// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asheville: three oscillators of the classic monosynth's panel, each at a footage or an LFO's speed, mixed with
//! noise, ring modulation and feedback, and drifting as its circuit warms.

pub mod oscillator;
pub mod preset;
pub mod settings;
mod sound;

use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

use self::oscillator::AshevilleOscillatorSettings;
use self::settings::AshevilleModel;
pub use self::sound::*;
use super::text;
use crate::constants::spec;
use crate::{declared, Layout, MatrixOffers, Part};

/// The footages Osc 1 and Osc 2 offer, each a pipe's length in feet, and Osc 3's, which offers its low range, LO, as
/// 0, first.
const FOOTAGES: [i64; 5] = [32, 16, 8, 4, 2];
const LOW_RANGE_FOOTAGES: [i64; 6] = [LOW_RANGE, 32, 16, 8, 4, 2];
/// Osc 3's low range, for an LFO, stored as 0 among the footages.
pub(super) const LOW_RANGE: i64 = 0;
/// How far the oscillators drift where they start, in percent.
const STARTING_DRIFT: i64 = 30;

pub static MODEL: SettingDeclaration<ChoiceKind<AshevilleModel>> = SettingDeclaration::new(
    spec::MODEL,
    text::MSG_MODEL,
    ChoiceKind::named(text::MSG_ASHEVILLE_MODEL_NAMES),
)
.defaulting_to(AshevilleModel::Classic);
pub static CHARACTER: SettingDeclaration<ChoiceKind<Character>> = SettingDeclaration::new(
    spec::CHARACTER,
    text::MSG_CHARACTER,
    ChoiceKind::named(text::MSG_ASHEVILLE_CHARACTER_NAMES),
)
.defaulting_to(Character::Warm);
/// Each oscillator's settings, Osc 1 to Osc 3.
pub static OSCILLATORS: [AshevilleOscillatorSettings; OSCILLATOR_COUNT] = [
    AshevilleOscillatorSettings::of(
        [
            (spec::OSC1_SPEED, text::MSG_OSC1_SPEED),
            (spec::OSC1_RATE, text::MSG_OSC1_RATE),
            (spec::OSC1_RANGE, text::MSG_OSC1_RANGE),
            (spec::OSC1_WAVE, text::MSG_OSC1_WAVE),
            (spec::OSC1_SHAPE, text::MSG_OSC1_SHAPE),
            (spec::OSC1_TUNE, text::MSG_OSC1_TUNE),
            (spec::OSC1_FINE, text::MSG_OSC1_FINE),
            (spec::OSC1_MIX, text::MSG_OSC1_MIX),
            (spec::OSC1_SUB, text::MSG_OSC1_SUB),
            (spec::OSC1_ON, text::MSG_OSC1_ON),
        ],
        (&FOOTAGES, text::MSG_ASHEVILLE_WAVE_NAMES),
        (16, Wave::Saw, 0, 80),
    ),
    AshevilleOscillatorSettings::of(
        [
            (spec::OSC2_SPEED, text::MSG_OSC2_SPEED),
            (spec::OSC2_RATE, text::MSG_OSC2_RATE),
            (spec::OSC2_RANGE, text::MSG_OSC2_RANGE),
            (spec::OSC2_WAVE, text::MSG_OSC2_WAVE),
            (spec::OSC2_SHAPE, text::MSG_OSC2_SHAPE),
            (spec::OSC2_TUNE, text::MSG_OSC2_TUNE),
            (spec::OSC2_FINE, text::MSG_OSC2_FINE),
            (spec::OSC2_MIX, text::MSG_OSC2_MIX),
            (spec::OSC2_SUB, text::MSG_OSC2_SUB),
            (spec::OSC2_ON, text::MSG_OSC2_ON),
        ],
        (&FOOTAGES, text::MSG_ASHEVILLE_WAVE_NAMES),
        (16, Wave::Saw, 8, 60),
    ),
    AshevilleOscillatorSettings::of(
        [
            (spec::OSC3_SPEED, text::MSG_OSC3_SPEED),
            (spec::OSC3_RATE, text::MSG_OSC3_RATE),
            (spec::OSC3_RANGE, text::MSG_OSC3_RANGE),
            (spec::OSC3_WAVE, text::MSG_OSC3_WAVE),
            (spec::OSC3_SHAPE, text::MSG_OSC3_SHAPE),
            (spec::OSC3_TUNE, text::MSG_OSC3_TUNE),
            (spec::OSC3_FINE, text::MSG_OSC3_FINE),
            (spec::OSC3_MIX, text::MSG_OSC3_MIX),
            (spec::OSC3_SUB, text::MSG_OSC3_SUB),
            (spec::OSC3_ON, text::MSG_OSC3_ON),
        ],
        (&LOW_RANGE_FOOTAGES, text::MSG_ASHEVILLE_OSC3_WAVE_NAMES),
        (32, Wave::Square, -5, 50),
    ),
];
pub static NOISE_LEVEL: SettingDeclaration<WholeKind> =
    declared::percent(spec::NOISE_LEVEL, text::MSG_NOISE_LEVEL, 0);
pub static RING: SettingDeclaration<WholeKind> = declared::percent(spec::RING, text::MSG_RING, 0);
pub static TUNE_SNAP: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(spec::TUNE_SNAP, text::MSG_TUNE_SNAP, FlagKind);
pub static DRIFT: SettingDeclaration<WholeKind> =
    declared::percent(spec::DRIFT, text::MSG_DRIFT, STARTING_DRIFT);
pub static FEEDBACK_ON: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(spec::FEEDBACK_ON, text::MSG_FEEDBACK_ON, FlagKind);
pub static FEEDBACK: SettingDeclaration<WholeKind> =
    declared::percent(spec::FEEDBACK, text::MSG_FEEDBACK, 0);

pub static ASHEVILLE: Part = Part {
    name: spec::ASHEVILLE,
    shown_name: text::MSG_ASHEVILLE_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[],
    // Each of the three oscillators, to read and to move, in place of one oscillator's.
    offers: MatrixOffers {
        sources: &[spec::OSC1, spec::OSC2, spec::OSC3],
        destinations: &[
            spec::OSC1_PITCH,
            spec::OSC1_PULSE_WIDTH,
            spec::OSC1_DETUNE,
            spec::OSC1_FINE,
            spec::OSC2_PITCH,
            spec::OSC2_PULSE_WIDTH,
            spec::OSC2_DETUNE,
            spec::OSC2_FINE,
            spec::OSC3_PITCH,
            spec::OSC3_PULSE_WIDTH,
            spec::OSC3_DETUNE,
            spec::OSC3_FINE,
            spec::OSC1_MIX,
            spec::OSC2_MIX,
            spec::OSC3_MIX,
        ],
    },
    unhooks: &[],
};
