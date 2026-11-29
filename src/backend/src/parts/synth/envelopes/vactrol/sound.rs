// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The vactrol: one photoresistor cell (`photocell.rs`), struck by a flash or lit while the key is held.

use llamatron_names::spec;

use crate::parts::synth::envelopes::{number, spec_number, word, EnvelopePart, Value};
use crate::parts::synth::photocell::{self, Cell, CellSettings, Lit};

/// What a vactrol takes where its spec names none: its cell's rise and fall and a strike's width, in seconds, and its
/// memory's share.
const DEFAULT_RISE: f64 = 0.012;
const DEFAULT_FALL: f64 = 0.25;
const DEFAULT_STRIKE_WIDTH: f64 = 0.002;
const DEFAULT_MEMORY: f64 = 0.3;

/// The vactrol from its settings: one photoresistor cell, its Response its rise and fall, struck by a flash as long as
/// its Trigger time, or lit while the key is held on a Trigger of Gate.
pub fn vactrol(spec: &Value) -> EnvelopePart {
    let (rise, fall) = match spec_number(spec, spec::RESPONSE) {
        Some(response) => photocell::rested_times(response),
        None => (
            number(spec, spec::RISE, DEFAULT_RISE),
            number(spec, spec::FALL, DEFAULT_FALL),
        ),
    };
    let lit = if word(spec, spec::TRIGGER, spec::TRIGGER) == spec::GATE {
        Lit::WhileHeld
    } else {
        Lit::ByFlash
    };
    EnvelopePart::Photocell(Cell::of(&CellSettings {
        rise,
        fall,
        age: number(spec, spec::AGE, 0.0),
        stability: number(spec, spec::STABILITY, 1.0),
        memory: number(spec, spec::MEMORY, DEFAULT_MEMORY),
        lit,
        flash: number(spec, spec::TRIGGER_TIME, DEFAULT_STRIKE_WIDTH),
    }))
}
