// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! MechaDrum: a drum machine of its own sounds in place of the oscillators, its machine's knobs drawn by the tab.

use llamatron_names::midi::MAX_CC_VALUE;
use llamatron_names::spec;
use llamatron_strings::synths;

use super::texts;
use crate::parts::{Condition, Control, Layout, LayoutItem, Part, Preset, Setting};

pub static MACHINE: Setting = Setting::new(
    spec::MACHINE,
    texts::MSG_MACHINE,
    Control::choice(
        &[
            spec::CLAP,
            spec::COWBELL,
            spec::HATS,
            spec::KARPLUS,
            spec::KICK,
            spec::RIM,
            spec::SNARE,
            spec::TOM,
        ],
        &texts::MSG_DRUM_MACHINE_NAMES,
    ),
    Preset::Text(spec::KICK),
);
pub static KICK_MODEL: Setting = model(
    spec::KICK_MODEL,
    &[spec::SINE, spec::HARD, spec::HELD, spec::MORPH],
    &texts::MSG_KICK_MODEL_NAMES,
);
pub static SNARE_MODEL: Setting = model(
    spec::SNARE_MODEL,
    &[spec::CLASSIC, spec::GATED],
    &texts::MSG_SNARE_MODEL_NAMES,
);
pub static CLAP_MODEL: Setting = model(
    spec::CLAP_MODEL,
    &[spec::LOOSE, spec::EVEN],
    &texts::MSG_CLAP_MODEL_NAMES,
);
pub static RIM_MODEL: Setting = model(
    spec::RIM_MODEL,
    &[spec::PLAIN, spec::CLIPPED],
    &texts::MSG_RIM_MODEL_NAMES,
);
pub static TOM_MODEL: Setting = model(
    spec::TOM_MODEL,
    &[spec::SKIN, spec::TRIANGLE],
    &texts::MSG_TOM_MODEL_NAMES,
);

/// The Model of a machine, starting on its first.
const fn model(
    key: &'static str,
    models: &'static [&'static str],
    names: &'static [&'static str],
) -> Setting {
    Setting::new(
        key,
        texts::MSG_MODEL,
        Control::choice(models, names),
        Preset::Text(models[0]),
    )
}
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
