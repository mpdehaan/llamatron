// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The low-pass gate in the Amp's place: the filters' gate, its cell the voice's amp itself, lit by a flash, the key
//! or Env 1, and shutting its lowpass, its VCA or both. Its settings beside its Trigger and Mode are the filters'
//! gate's; the Amp's own circuit stays clean beside it.

use llamatron_names::{spec, words};

use super::texts;
use crate::parts::synth::filters::low_pass_gate::{
    AGE, GATE_KEY_TRACK, GATE_RESONANCE, MEMORY, OPEN, PING_TIME, RESPONSE, SIGNAL, STABILITY,
    TRIGGER_TIME,
};
use crate::parts::{Condition, Control, Layout, LayoutItem, Part, Preset, Read, Setting};

/// What lights the gate in the Amp's place: a flash, the key, or Env 1, which opens the Amp.
pub static TRIGGER: Setting = Setting {
    key: spec::TRIGGER,
    label: texts::MSG_TRIGGER,
    shown: None,
    control: Control::Choice {
        choices: &[spec::TRIGGER, spec::GATE, spec::ENV1],
        names: &texts::MSG_TRIGGER_NAMES,
    },
    default: Preset::Text(spec::TRIGGER),
    read: Read::AsWritten,
};
/// What the gate in the Amp's place shuts: its VCA, its lowpass or both.
pub static GATE_MODE: Setting = Setting {
    key: spec::GATE_MODE,
    label: texts::MSG_GATE_MODE,
    shown: None,
    control: Control::Choice {
        choices: &[spec::VCA, spec::LOWPASS, spec::BOTH],
        names: &texts::MSG_GATE_MODE_NAMES,
    },
    default: Preset::Text(spec::BOTH),
    read: Read::AsWritten,
};

pub static LOW_PASS_GATE: Part = Part {
    name: words::LOW_PASS_GATE_AMP,
    shown_name: texts::MSG_LOW_PASS_GATE_NAME,
    settings: &[
        &TRIGGER,
        &TRIGGER_TIME,
        &GATE_MODE,
        &SIGNAL,
        &PING_TIME,
        &GATE_RESONANCE,
        &OPEN,
        &GATE_KEY_TRACK,
        &RESPONSE,
        &MEMORY,
        &AGE,
        &STABILITY,
    ],
    layout: Layout::Items(&[
        LayoutItem::Setting(&TRIGGER),
        // A flash's length acts only while a flash lights the gate.
        LayoutItem::When(Condition::Is(spec::TRIGGER, spec::TRIGGER), &TRIGGER_TIME),
        LayoutItem::Setting(&GATE_MODE),
        LayoutItem::Setting(&SIGNAL),
        // A ping's length acts only while a ping is in the Signal.
        LayoutItem::When(Condition::IsNot(spec::SIGNAL, spec::OSCILLATOR), &PING_TIME),
        LayoutItem::Setting(&GATE_RESONANCE),
        LayoutItem::Setting(&OPEN),
        LayoutItem::Setting(&GATE_KEY_TRACK),
        LayoutItem::Setting(&RESPONSE),
        LayoutItem::Setting(&MEMORY),
        LayoutItem::Setting(&AGE),
        LayoutItem::Setting(&STABILITY),
    ]),
    starts_on: &[],
    changes: &[],
};
