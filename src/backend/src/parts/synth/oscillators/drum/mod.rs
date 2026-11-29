// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! MechaDrum: a drum machine of its own sounds in place of the oscillators, its machine's knobs drawn by the tab.

use llamatron_names::spec;

use super::texts;
use crate::parts::{Control, Layout, LayoutItem, Part, Preset, Read, Setting};

pub static MACHINE: Setting = Setting {
    key: spec::MACHINE,
    label: texts::MSG_MACHINE,
    shown: None,
    control: Control::Choice {
        choices: &[
            spec::KICK,
            spec::HARD_KICK,
            spec::SYNTH_KICK,
            spec::SNARE,
            spec::CLAP,
            spec::RIM,
            spec::HATS,
            spec::COWBELL,
            spec::ACOUSTIC_TOM,
            spec::KARPLUS_DRUM,
        ],
        names: &texts::MSG_DRUM_MACHINE_NAMES,
    },
    default: Preset::Text(spec::KICK),
    read: Read::AsWritten,
};
pub static CHOKE: Setting = Setting {
    key: spec::CHOKE,
    label: texts::MSG_CHOKE,
    shown: None,
    control: Control::Bounded {
        lowest: 0,
        highest: 16,
        unit: texts::MSG_DRUM_CHOKE_UNIT,
        zero: Some(spec::NONE),
    },
    default: Preset::Whole(0),
    read: Read::AsWritten,
};
pub static OVERLAP: Setting = Setting {
    key: spec::OVERLAP,
    label: texts::MSG_OVERLAP,
    shown: None,
    control: Control::Toggle,
    default: Preset::Flag(false),
    read: Read::AsWritten,
};
/// The highest a knob turns to, as a MIDI controller's.
const MOST_KNOB: i64 = 127;

/// The machine's five knobs, each a gauge.
pub static KNOBS: Setting = Setting {
    key: spec::KNOBS,
    label: texts::MSG_KNOBS,
    shown: None,
    control: Control::Gauges {
        highest: MOST_KNOB,
        labels: &texts::MSG_KNOB_LABELS,
    },
    default: Preset::List(&[
        Preset::Whole(64),
        Preset::Whole(64),
        Preset::Whole(64),
        Preset::Whole(64),
        Preset::Whole(64),
    ]),
    read: Read::AsWritten,
};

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
