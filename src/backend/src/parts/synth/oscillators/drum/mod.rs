// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! MechaDrum: a drum machine of its own sounds in place of the oscillators, its machine's knobs drawn by the tab.

use llamatron_names::midi::MAX_CC_VALUE;
use llamatron_names::spec;
use llamatron_strings::synths;

use super::texts;
use crate::parts::{Control, Layout, LayoutItem, Part, Preset, Setting};

pub static MACHINE: Setting = Setting::new(
    spec::MACHINE,
    texts::MSG_MACHINE,
    Control::choice(
        &[
            spec::ACOUSTIC_TOM,
            spec::CLAP,
            spec::CLIPPED_RIM,
            spec::COWBELL,
            spec::EVEN_CLAP,
            spec::GATED_SNARE,
            spec::HARD_KICK,
            spec::HATS,
            spec::HELD_KICK,
            spec::KARPLUS_DRUM,
            spec::KICK,
            spec::RIM,
            spec::SNARE,
            spec::SYNTH_KICK,
            spec::TRIANGLE_TOM,
        ],
        &texts::MSG_DRUM_MACHINE_NAMES,
    ),
    Preset::Text(spec::KICK),
);
pub static CHOKE: Setting = Setting::new(
    spec::CHOKE,
    texts::MSG_CHOKE,
    Control::Bounded {
        lowest: 0,
        highest: 16,
        unit: synths::MSG_NUMBER_SHOWN,
        zero: Some(spec::NONE),
    },
    Preset::Whole(0),
);
pub static OVERLAP: Setting = Setting::off(spec::OVERLAP, texts::MSG_OVERLAP);

/// The machine's five knobs, each a gauge.
pub static KNOBS: Setting = Setting::new(
    spec::KNOBS,
    texts::MSG_KNOBS,
    Control::Gauges {
        highest: MAX_CC_VALUE,
        labels: &texts::MSG_KNOB_LABELS,
    },
    Preset::List(&[
        Preset::Whole(64),
        Preset::Whole(64),
        Preset::Whole(64),
        Preset::Whole(64),
        Preset::Whole(64),
    ]),
);

pub static DRUM: Part = Part {
    name: spec::DRUM,
    shown_name: texts::MSG_DRUM_NAME,
    settings: &[&MACHINE, &CHOKE, &OVERLAP, &KNOBS],
    layout: Layout::Items(&[
        LayoutItem::Setting(&MACHINE),
        LayoutItem::Setting(&CHOKE),
        LayoutItem::Setting(&OVERLAP),
        LayoutItem::Setting(&KNOBS),
    ]),
    starts_on: &[],
    changes: &[],
    offers: super::ONE_OSCILLATOR,
    unhooks: &[],
};
