// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Diode: a ladder of diodes, softer and squelchier, and in its Modded circuit the oscillator moving its cutoff.

mod settings;
mod sound;

pub use self::settings::{Circuit, DiodeFilter};
pub use self::sound::*;
use super::{text, CUTOFF, DRIVE, ENV_AMOUNT, KEY_TRACK, RESONANCE};
use crate::constants::spec;
use crate::synth::constants::part_values;
use crate::{Condition, Control, Layout, LayoutItem, Offers, Part, Preset, Setting};

/// How much harder Drive pushes the Diode than the other filters.
const DIODE_PUSH: f64 = 1.5;
/// How far an Env amount below zero closes the Diode, in octaves at full.
const ENV_MOD_DIP: f64 = 0.5;
/// How many octaves Filter FM moves the cutoff at full, by the oscillator at full level.
const FM_OCTAVES: f64 = 2.0;

pub static CIRCUIT: Setting = Setting::new(
    part_values::CIRCUIT,
    text::MSG_CIRCUIT,
    Control::choice(&[spec::STOCK, part_values::MODDED], &text::MSG_CIRCUITS),
    Preset::Text(spec::STOCK),
);
pub static FILTER_FM: Setting = Setting::percent(spec::FILTER_FM, text::MSG_FILTER_FM, 0);

pub static DIODE: Part = Part {
    name: spec::DIODE,
    shown_name: text::MSG_DIODE_NAME,
    settings: &[&CIRCUIT, &CUTOFF, &RESONANCE, &ENV_AMOUNT, &FILTER_FM, &KEY_TRACK, &DRIVE],
    layout: Layout::Items(&[
        LayoutItem::Setting(&CIRCUIT),
        LayoutItem::Setting(&CUTOFF),
        LayoutItem::Setting(&RESONANCE),
        LayoutItem::Setting(&ENV_AMOUNT),
        // The Filter FM is a modification: it shows only with the Circuit set to Modded.
        LayoutItem::When(Condition::Is(part_values::CIRCUIT, part_values::MODDED), &FILTER_FM),
        LayoutItem::Setting(&KEY_TRACK),
        LayoutItem::Setting(&DRIVE),
    ]),
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
