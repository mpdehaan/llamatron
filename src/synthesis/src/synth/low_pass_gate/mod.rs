// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The low-pass gate: one photoresistor that sets both loudness and cutoff, lit by a lamp, so that a note closes as it
//! fades; lit by a flash, the key, or an envelope, and fed the oscillators, a ping or both. One part the Filter and the
//! Amp both offer: in the Filter's place it is the filter, in the Amp's the amp, each place its own choices of what
//! lights it and what it shuts.

mod settings;
mod sound;
pub mod text;

use llamatron_core::editing::kinds::choice::Choice;
use llamatron_core::editing::kinds::whole::Whole;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

pub use self::settings::{GateInAmp, GateInFilter, GatePlace, InAmp, InFilter, LowPassGate};
pub use self::sound::*;
use crate::constants::spec;
use crate::synth::constants::part_values;
use crate::{keys, Layout, Offers, Part, Unhook, Unit};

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
pub static TRIGGER: SettingDeclaration<Choice<GateLight>> = SettingDeclaration::new(
    spec::TRIGGER,
    text::MSG_TRIGGER,
    Choice::only_named(text::MSG_TRIGGERS_IN_FILTER),
)
.starting(GateLight::Flash);
pub static TRIGGER_TIME: SettingDeclaration<Whole> =
    keys::gauge(spec::TRIGGER_TIME, text::MSG_TRIGGER_TIME, FLASH_TENTHS, Unit::TenthMilliseconds)
        .starting(STARTING_FLASH);
/// What the gate shuts in the Filter's place, its lowpass or both.
pub static GATE_MODE: SettingDeclaration<Choice<GateMode>> = SettingDeclaration::new(
    spec::GATE_MODE,
    text::MSG_MODE,
    Choice::only_named(text::MSG_GATE_MODES_IN_FILTER),
)
.starting(GateMode::Both);
pub static SIGNAL: SettingDeclaration<Choice<GateSignal>> =
    SettingDeclaration::new(spec::SIGNAL, text::MSG_SIGNAL, Choice::named(text::MSG_SIGNALS))
        .starting(GateSignal::Oscillator);
pub static PING_TIME: SettingDeclaration<Whole> =
    keys::gauge(spec::PING_TIME, text::MSG_PING_TIME, PING_TENTHS, Unit::TenthMilliseconds)
        .starting(STARTING_PING);
pub static GATE_RESONANCE: SettingDeclaration<Whole> =
    keys::percent(spec::RESONANCE, text::MSG_RESONANCE, 0);
pub static OPEN: SettingDeclaration<Whole> =
    keys::gauge(spec::OPEN, text::MSG_OPEN, OPEN_HERTZ, Unit::Hertz).starting(STARTING_OPEN);
pub static GATE_KEY_TRACK: SettingDeclaration<Whole> =
    keys::percent(spec::KEY_TRACK, text::MSG_KEY_TRACK, 0);
pub static RESPONSE: SettingDeclaration<Whole> =
    keys::percent(spec::RESPONSE, text::MSG_RESPONSE, STARTING_RESPONSE);
pub static MEMORY: SettingDeclaration<Whole> =
    keys::percent(spec::MEMORY, text::MSG_MEMORY, STARTING_MEMORY);
pub static AGE: SettingDeclaration<Whole> = keys::percent(spec::AGE, text::MSG_AGE, 0);
pub static STABILITY: SettingDeclaration<Whole> =
    keys::percent(spec::STABILITY, text::MSG_STABILITY, STARTING_STABILITY);

/// The gate in the Filter's place.
pub static IN_FILTER: Part = Part {
    name: spec::LOW_PASS_GATE,
    shown_name: text::MSG_LOW_PASS_GATE_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[],
    offers: Offers::NOTHING,
    // In the Filter's place the gate is the filter: Env 2 sweeps it no more.
    unhooks: &[Unhook::always(spec::DISCONNECT_FILTER)],
};

/// What lights the gate in the Amp's place: a flash, the key, or Env 1, which opens the Amp.
pub static TRIGGER_IN_AMP: SettingDeclaration<Choice<GateLight>> = SettingDeclaration::new(
    spec::TRIGGER,
    text::MSG_TRIGGER,
    Choice::only_named(text::MSG_TRIGGERS_IN_AMP),
)
.starting(GateLight::Flash);
/// What the gate in the Amp's place shuts: its VCA, its lowpass or both.
pub static GATE_MODE_IN_AMP: SettingDeclaration<Choice<GateMode>> = SettingDeclaration::new(
    spec::GATE_MODE,
    text::MSG_MODE,
    Choice::only_named(text::MSG_GATE_MODES_IN_AMP),
)
.starting(GateMode::Both);

/// The gate in the Amp's place, the Amp's own circuit clean beside it.
pub static IN_AMP: Part = Part {
    name: part_values::LOW_PASS_GATE_AMP,
    shown_name: text::MSG_LOW_PASS_GATE_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[],
    offers: Offers::NOTHING,
    // In the Amp's place the gate is the note's envelope: Env 1 opens no Amp after it, and Env 2 sweeps no filter
    // before it.
    unhooks: &[Unhook::always(spec::DISCONNECT_AMP), Unhook::always(spec::DISCONNECT_FILTER)],
};
