// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Diode: a ladder of diodes, softer and squelchier, and in its Modded circuit the oscillator moving its cutoff.

mod sound;

use llamatron_names::{spec, words};
use rmpv::Value;

pub use self::sound::*;
use super::texts;
use super::{
    FilterMode, FilterRate, FilterRules, OwnSettings, CUTOFF, DRIVE, ENVELOPE_OCTAVES, ENV_AMOUNT,
    KEY_TRACK, RESONANCE,
};
use crate::dsp::OCTAVE;
use crate::parts::{
    Condition, Control, Layout, LayoutItem, Offers, Part, Preset, Read, Setting, Unit,
};
use crate::protocol::values::{number, word};

/// How much harder Drive pushes the Diode than the other filters.
const DIODE_PUSH: f64 = 1.5;
/// How far an Env amount below zero closes the Diode, in octaves at full.
const ENV_MOD_DIP: f64 = 0.5;
/// How many octaves Filter FM moves the cutoff at full, by the oscillator at full level.
const FM_OCTAVES: f64 = 2.0;

/// How the Diode is built: low-pass alone, pushed harder, its circuit at a rate of its own, four stages, its envelope
/// mapped as the acid bass's is, and Filter FM on its Modded circuit.
pub(crate) static RULES: FilterRules = FilterRules {
    modes: &[FilterMode::Low],
    push: DIODE_PUSH,
    saturates: false,
    rate: FilterRate::Own,
    four_stages: true,
    own_settings,
};

/// The acid bass's measured mapping: the Env amount sets how far the envelope sweeps, and lowers where the sweep starts,
/// by the cutoff's place in the circuit's range; an amount below zero closes the filter instead. The Filter FM, the
/// oscillator moving the cutoff for growl, is a modification: none on Stock.
fn own_settings(spec: &Value, own: &mut OwnSettings) {
    if own.amount >= 0.0 {
        let (scale, offset) = envelope_mapping(own.cutoff, own.amount);
        own.cutoff *= OCTAVE.powf(-scale * offset);
        own.amount = scale / ENVELOPE_OCTAVES;
    } else {
        own.cutoff *= OCTAVE.powf(-ENV_MOD_DIP * own.amount.abs());
    }
    if word(spec, words::CIRCUIT, spec::STOCK) == words::MODDED {
        own.fm = number(spec, spec::FILTER_FM, 0.0) * FM_OCTAVES;
    }
}

pub static CIRCUIT: Setting = Setting {
    key: words::CIRCUIT,
    label: texts::MSG_CIRCUIT,
    shown: None,
    control: Control::Choice {
        choices: &[spec::STOCK, words::MODDED],
        names: &texts::MSG_CIRCUITS,
    },
    default: Preset::Text(spec::STOCK),
    read: Read::AsWritten,
};
pub static FILTER_FM: Setting = Setting {
    key: spec::FILTER_FM,
    label: texts::MSG_FILTER_FM,
    shown: None,
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(0),
    read: Read::Fraction,
};

pub static DIODE: Part = Part {
    name: spec::DIODE,
    shown_name: texts::MSG_DIODE_NAME,
    settings: &[
        &CIRCUIT,
        &CUTOFF,
        &RESONANCE,
        &ENV_AMOUNT,
        &FILTER_FM,
        &KEY_TRACK,
        &DRIVE,
    ],
    layout: Layout::Items(&[
        LayoutItem::Setting(&CIRCUIT),
        LayoutItem::Setting(&CUTOFF),
        LayoutItem::Setting(&RESONANCE),
        LayoutItem::Setting(&ENV_AMOUNT),
        // The Filter FM is a modification: it shows only with the Circuit set to Modded.
        LayoutItem::When(Condition::Is(words::CIRCUIT, words::MODDED), &FILTER_FM),
        LayoutItem::Setting(&KEY_TRACK),
        LayoutItem::Setting(&DRIVE),
    ]),
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
