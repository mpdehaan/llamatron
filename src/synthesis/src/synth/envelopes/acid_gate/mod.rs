// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The acid gate: the acid bass's envelopes, its accent swelling the amp and sweeping the filter through a capacitor;
//! on its Modded circuit the classic modifications' sweep, decays and soft attack are its own.

mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

pub(crate) use self::settings::AcidGateEnvelope;
pub(crate) use self::sound::*;
use crate::constants::spec;
use crate::synth::circuit::CircuitRevision;
use crate::synth::constants::part_values;
use crate::synth::text as synth_text;
use crate::{declared, MatrixOffers, Part, Unit};

/// Where the Acid gate's settings start, and the ranges of its accent's threshold, in velocity, and of its times.
const STARTING_ACCENT: i64 = 60;
const THRESHOLD_VELOCITY: (i64, i64) = (1, 127);
const STARTING_THRESHOLD: i64 = 110;
const STARTING_SWEEP: i64 = 50;
const ACCENT_DECAY_MILLISECONDS: (i64, i64) = (30, 1_000);
const STARTING_ACCENT_DECAY: i64 = 200;
const AMP_DECAY_MILLISECONDS: (i64, i64) = (200, 8_000);
const STARTING_AMP_DECAY: i64 = 1_500;
const SOFT_ATTACK_TENTHS: (i64, i64) = (3, 300);
const STARTING_SOFT_ATTACK: i64 = 30;

pub(crate) static CIRCUIT: SettingDeclaration<ChoiceKind<CircuitRevision>> =
    SettingDeclaration::new(
        part_values::CIRCUIT,
        synth_text::MSG_CIRCUIT,
        ChoiceKind::named(text::MSG_ACID_GATE_CIRCUIT_NAMES),
    )
    .defaulting_to(CircuitRevision::Stock);
pub(crate) static ACCENT: SettingDeclaration<WholeKind> =
    declared::percent(spec::ACCENT, text::MSG_ACCENT, STARTING_ACCENT);
pub(crate) static ACCENT_THRESHOLD: SettingDeclaration<WholeKind> = declared::bounded(
    spec::ACCENT_THRESHOLD,
    text::MSG_ACCENT_THRESHOLD,
    THRESHOLD_VELOCITY,
    text::MSG_ACID_GATE_ACCENT_THRESHOLD_UNIT,
)
.defaulting_to(STARTING_THRESHOLD);
pub(crate) static ACCENT_SWEEP: SettingDeclaration<WholeKind> =
    declared::percent(spec::ACCENT_SWEEP, text::MSG_ACCENT_SWEEP, STARTING_SWEEP);
pub(crate) static ACCENT_DECAY: SettingDeclaration<WholeKind> =
    declared::milliseconds(spec::ACCENT_DECAY, text::MSG_ACCENT_DECAY, ACCENT_DECAY_MILLISECONDS)
        .defaulting_to(STARTING_ACCENT_DECAY);
pub(crate) static AMP_DECAY: SettingDeclaration<WholeKind> =
    declared::milliseconds(spec::AMP_DECAY, text::MSG_AMP_DECAY, AMP_DECAY_MILLISECONDS)
        .defaulting_to(STARTING_AMP_DECAY);
pub(crate) static SOFT_ATTACK: SettingDeclaration<WholeKind> = declared::gauge(
    spec::SOFT_ATTACK,
    text::MSG_SOFT_ATTACK,
    SOFT_ATTACK_TENTHS,
    Unit::TenthMilliseconds,
)
.defaulting_to(STARTING_SOFT_ATTACK);

pub(crate) static ACID_GATE: Part = Part {
    name: spec::ACID_GATE,
    shown_name: text::MSG_ACID_GATE_NAME,
    offers: MatrixOffers::NOTHING,
    unhooks: &[],
};
