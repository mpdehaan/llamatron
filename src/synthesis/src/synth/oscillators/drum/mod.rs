// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! MechaDrum: a drum machine of its own sounds in place of the oscillators, its machine's knobs drawn by the tab.

pub mod preset;
mod settings;

pub use self::settings::DrumOscillators;
use super::drum_voice::{
    CHOKE, CLAP_MODEL, KICK_MODEL, KNOBS, MACHINE, OVERLAP, RIM_MODEL, SNARE_MODEL, TOM_MODEL,
};
use super::text;
use crate::constants::spec;
use crate::{Condition, Layout, LayoutItem, Part};

pub static DRUM: Part = Part {
    name: spec::DRUM,
    shown_name: text::MSG_DRUM_NAME,
    settings: &[
        &MACHINE,
        &KICK_MODEL,
        &SNARE_MODEL,
        &CLAP_MODEL,
        &RIM_MODEL,
        &TOM_MODEL,
        &CHOKE,
        &OVERLAP,
        &KNOBS,
    ],
    layout: Layout::Items(&[
        LayoutItem::Setting(&MACHINE),
        LayoutItem::When(Condition::Is(spec::MACHINE, spec::KICK), &KICK_MODEL),
        LayoutItem::When(Condition::Is(spec::MACHINE, spec::SNARE), &SNARE_MODEL),
        LayoutItem::When(Condition::Is(spec::MACHINE, spec::CLAP), &CLAP_MODEL),
        LayoutItem::When(Condition::Is(spec::MACHINE, spec::RIM), &RIM_MODEL),
        LayoutItem::When(Condition::Is(spec::MACHINE, spec::TOM), &TOM_MODEL),
        LayoutItem::Setting(&CHOKE),
        LayoutItem::Setting(&OVERLAP),
        LayoutItem::Setting(&KNOBS),
    ]),
    starts_on: &[],
    changes: &[],
    offers: super::ONE_OSCILLATOR,
    unhooks: &[],
};
