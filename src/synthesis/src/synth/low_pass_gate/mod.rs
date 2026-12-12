// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The low-pass gate: one photoresistor that sets both loudness and cutoff, lit by a lamp, so that a note closes as it
//! fades; lit by a flash, the key, or an envelope, and fed the oscillators, a ping or both. One part the Filter and the
//! Amp both offer: in the Filter's place it is the filter, in the Amp's the amp, each place its own choices of what
//! lights it and what it shuts.

mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

pub(crate) use self::settings::{GateInAmp, GateInFilter};
pub use self::sound::*;
use crate::constants::spec;
use crate::synth::constants::part_values;
use crate::synth::sound::settings::{DISCONNECT_AMP, DISCONNECT_FILTER};
use crate::synth::text as synth_text;
use crate::{declared, MatrixOffers, Part, Unit};

/// A flash's and a ping's length, in tenths of a millisecond, and where each starts; the gate's Open cutoff, in hertz,
/// and where it starts; where its cell's Response, Memory and Stability start, in percent.
const FLASH_TENTHS: (i64, i64) = (5, 500);
const STARTING_FLASH: i64 = 20;
const PING_TENTHS: (i64, i64) = (5, 200);
const STARTING_PING: i64 = 10;
const OPEN_HERTZ: (i64, i64) = (100, 16_000);
const STARTING_OPEN: i64 = 7_000;
const STARTING_RESPONSE: i64 = 67;
const STARTING_MEMORY: i64 = 30;
const STARTING_STABILITY: i64 = 100;

/// What lights the gate in the Filter's place: a flash, the key, or any envelope.
pub(crate) static TRIGGER: SettingDeclaration<ChoiceKind<GateTrigger>> = SettingDeclaration::new(
    spec::TRIGGER,
    synth_text::MSG_TRIGGER,
    ChoiceKind::only_named(text::MSG_TRIGGERS_IN_FILTER),
)
.defaulting_to(GateTrigger::Flash);
pub(crate) static TRIGGER_TIME: SettingDeclaration<WholeKind> = declared::gauge(
    spec::TRIGGER_TIME,
    synth_text::MSG_TRIGGER_TIME,
    FLASH_TENTHS,
    Unit::TenthMilliseconds,
)
.defaulting_to(STARTING_FLASH);
/// What the gate shuts in the Filter's place, its lowpass or both.
pub(crate) static GATE_MODE: SettingDeclaration<ChoiceKind<GateMode>> = SettingDeclaration::new(
    spec::GATE_MODE,
    synth_text::MSG_MODE,
    ChoiceKind::only_named(text::MSG_GATE_MODES_IN_FILTER),
)
.defaulting_to(GateMode::Both);
pub(crate) static SIGNAL: SettingDeclaration<ChoiceKind<GateSignal>> =
    SettingDeclaration::new(spec::SIGNAL, text::MSG_SIGNAL, ChoiceKind::named(text::MSG_SIGNALS))
        .defaulting_to(GateSignal::Oscillator);
pub(crate) static PING_TIME: SettingDeclaration<WholeKind> =
    declared::gauge(spec::PING_TIME, text::MSG_PING_TIME, PING_TENTHS, Unit::TenthMilliseconds)
        .defaulting_to(STARTING_PING);
pub(crate) static GATE_RESONANCE: SettingDeclaration<WholeKind> =
    declared::percent(spec::RESONANCE, synth_text::MSG_RESONANCE, 0);
pub(crate) static OPEN: SettingDeclaration<WholeKind> =
    declared::gauge(spec::OPEN, text::MSG_OPEN, OPEN_HERTZ, Unit::Hertz)
        .defaulting_to(STARTING_OPEN);
pub(crate) static GATE_KEY_TRACK: SettingDeclaration<WholeKind> =
    declared::percent(spec::KEY_TRACK, synth_text::MSG_KEY_TRACK, 0);
pub(crate) static RESPONSE: SettingDeclaration<WholeKind> =
    declared::percent(spec::RESPONSE, synth_text::MSG_RESPONSE, STARTING_RESPONSE);
pub(crate) static MEMORY: SettingDeclaration<WholeKind> =
    declared::percent(spec::MEMORY, synth_text::MSG_MEMORY, STARTING_MEMORY);
pub(crate) static AGE: SettingDeclaration<WholeKind> =
    declared::percent(spec::AGE, synth_text::MSG_AGE, 0);
pub(crate) static STABILITY: SettingDeclaration<WholeKind> =
    declared::percent(spec::STABILITY, synth_text::MSG_STABILITY, STARTING_STABILITY);

/// The gate in the Filter's place.
pub static IN_FILTER: Part = Part {
    name: spec::LOW_PASS_GATE,
    shown_name: text::MSG_LOW_PASS_GATE_NAME,
    offers: MatrixOffers::NOTHING,
    // In the Filter's place the gate is the filter: Env 2 sweeps it no more.
    unhooks: &[DISCONNECT_FILTER.id()],
};

/// What lights the gate in the Amp's place: a flash, the key, or Env 1, which opens the Amp.
pub(crate) static TRIGGER_IN_AMP: SettingDeclaration<ChoiceKind<GateTrigger>> =
    SettingDeclaration::new(
        spec::TRIGGER,
        synth_text::MSG_TRIGGER,
        ChoiceKind::only_named(text::MSG_TRIGGERS_IN_AMP),
    )
    .defaulting_to(GateTrigger::Flash);
/// What the gate in the Amp's place shuts: its VCA, its lowpass or both.
pub(crate) static GATE_MODE_IN_AMP: SettingDeclaration<ChoiceKind<GateMode>> =
    SettingDeclaration::new(
        spec::GATE_MODE,
        synth_text::MSG_MODE,
        ChoiceKind::only_named(text::MSG_GATE_MODES_IN_AMP),
    )
    .defaulting_to(GateMode::Both);

/// The gate in the Amp's place, the Amp's own circuit clean beside it.
pub static IN_AMP: Part = Part {
    name: part_values::LOW_PASS_GATE_AMP,
    shown_name: text::MSG_LOW_PASS_GATE_NAME,
    offers: MatrixOffers::NOTHING,
    // In the Amp's place the gate is the note's envelope: Env 1 opens no Amp after it, and Env 2 sweeps no filter
    // before it.
    unhooks: &[DISCONNECT_AMP.id(), DISCONNECT_FILTER.id()],
};
