// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The low-pass gate: one photoresistor that sets both loudness and cutoff, lit by a lamp, so that a note closes as it
//! fades; lit by a flash, the key, or an envelope, and fed the oscillators, a ping or both. One part the Filter and the
//! Amp both offer: in the Filter's place it is the filter, in the Amp's the amp, each place its own choices of what
//! lights it and what it shuts.

mod sound;
pub mod texts;

use llamatron_names::{part_values, spec};

pub use self::sound::*;
use crate::parts::{
    Condition, Control, Layout, LayoutItem, Offers, Part, Preset, Read, Setting, Unhook, Unit,
};

/// What lights the gate in the Filter's place: a flash, the key, or any envelope.
pub static TRIGGER: Setting = Setting::new(
    spec::TRIGGER,
    texts::MSG_TRIGGER,
    Control::choice(
        &[
            spec::TRIGGER,
            spec::GATE,
            spec::ENV1,
            spec::ENV2,
            spec::ENV3,
        ],
        &texts::MSG_TRIGGERS_IN_FILTER,
    ),
    Preset::Text(spec::TRIGGER),
);
pub static TRIGGER_TIME: Setting = Setting {
    read: Read::SecondsFromTenths,
    ..Setting::new(
        spec::TRIGGER_TIME,
        texts::MSG_TRIGGER_TIME,
        Control::gauge(5, 500, Unit::TenthMilliseconds),
        Preset::Whole(20),
    )
};
/// What the gate shuts in the Filter's place, its lowpass or both.
pub static GATE_MODE: Setting = Setting::new(
    spec::GATE_MODE,
    texts::MSG_MODE,
    Control::choice(
        &[spec::LOWPASS, spec::BOTH],
        &texts::MSG_GATE_MODES_IN_FILTER,
    ),
    Preset::Text(spec::BOTH),
);
pub static SIGNAL: Setting = Setting::new(
    spec::SIGNAL,
    texts::MSG_SIGNAL,
    Control::choice(
        &[spec::OSCILLATOR, spec::PING, spec::BOTH],
        &texts::MSG_SIGNALS,
    ),
    Preset::Text(spec::OSCILLATOR),
);
pub static PING_TIME: Setting = Setting {
    read: Read::SecondsFromTenths,
    ..Setting::new(
        spec::PING_TIME,
        texts::MSG_PING_TIME,
        Control::gauge(5, 200, Unit::TenthMilliseconds),
        Preset::Whole(10),
    )
};
pub static GATE_RESONANCE: Setting = Setting::percent(spec::RESONANCE, texts::MSG_RESONANCE, 0);
pub static OPEN: Setting = Setting::new(
    spec::OPEN,
    texts::MSG_OPEN,
    Control::gauge(100, 16000, Unit::Hertz),
    Preset::Whole(7000),
);
pub static GATE_KEY_TRACK: Setting = Setting::percent(spec::KEY_TRACK, texts::MSG_KEY_TRACK, 0);
pub static RESPONSE: Setting = Setting::percent(spec::RESPONSE, texts::MSG_RESPONSE, 67);
pub static MEMORY: Setting = Setting::percent(spec::MEMORY, texts::MSG_MEMORY, 30);
pub static AGE: Setting = Setting::percent(spec::AGE, texts::MSG_AGE, 0);
pub static STABILITY: Setting = Setting::percent(spec::STABILITY, texts::MSG_STABILITY, 100);

/// The gate in the Filter's place.
pub static IN_FILTER: Part = Part {
    name: spec::LOW_PASS_GATE,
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
    offers: Offers::NOTHING,
    // In the Filter's place the gate is the filter: Env 2 sweeps it no more.
    unhooks: &[Unhook::always(spec::DISCONNECT_FILTER)],
};

/// What lights the gate in the Amp's place: a flash, the key, or Env 1, which opens the Amp.
pub static TRIGGER_IN_AMP: Setting = Setting::new(
    spec::TRIGGER,
    texts::MSG_TRIGGER,
    Control::choice(
        &[spec::TRIGGER, spec::GATE, spec::ENV1],
        &texts::MSG_TRIGGERS_IN_AMP,
    ),
    Preset::Text(spec::TRIGGER),
);
/// What the gate in the Amp's place shuts: its VCA, its lowpass or both.
pub static GATE_MODE_IN_AMP: Setting = Setting::new(
    spec::GATE_MODE,
    texts::MSG_MODE,
    Control::choice(
        &[spec::VCA, spec::LOWPASS, spec::BOTH],
        &texts::MSG_GATE_MODES_IN_AMP,
    ),
    Preset::Text(spec::BOTH),
);

/// The gate in the Amp's place, the Amp's own circuit clean beside it.
pub static IN_AMP: Part = Part {
    name: part_values::LOW_PASS_GATE_AMP,
    shown_name: texts::MSG_LOW_PASS_GATE_NAME,
    settings: &[
        &TRIGGER_IN_AMP,
        &TRIGGER_TIME,
        &GATE_MODE_IN_AMP,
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
        LayoutItem::Setting(&TRIGGER_IN_AMP),
        // A flash's length acts only while a flash lights the gate.
        LayoutItem::When(Condition::Is(spec::TRIGGER, spec::TRIGGER), &TRIGGER_TIME),
        LayoutItem::Setting(&GATE_MODE_IN_AMP),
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
    offers: Offers::NOTHING,
    // In the Amp's place the gate is the note's envelope: Env 1 opens no Amp after it, and Env 2 sweeps no filter
    // before it.
    unhooks: &[
        Unhook::always(spec::DISCONNECT_AMP),
        Unhook::always(spec::DISCONNECT_FILTER),
    ],
};
