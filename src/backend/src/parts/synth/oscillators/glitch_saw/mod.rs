// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Glitch Saw: six saws, or other waves, for aggressive basses, with an envelope of their own.

pub mod envelope;
mod sound;
pub mod squelch;
pub mod texts;
pub mod waves;

use llamatron_names::spec;
use llamatron_strings::synths;

pub use self::sound::*;
use super::grain::GRAIN;
use crate::parts::{
    Column, Condition, Control, Layout, LayoutItem, Offers, Part, Preset, Read, Setting, Unhook,
    Zone, KNOB_TOP,
};

pub const FOLD_OVER_DIVISOR: i64 = 100;
const LEAST_FOLD_OVER: i64 = 100;
const MOST_FOLD_OVER: i64 = 800;

pub static MODE: Setting = Setting::new(
    spec::MODE,
    texts::MSG_MODE,
    Control::choice(
        &[spec::NORMAL, spec::BENT, spec::METAL],
        &texts::MSG_MODE_NAMES,
    ),
    Preset::Text(spec::NORMAL),
);
pub static SOURCE: Setting = Setting::new(
    spec::SOURCE,
    texts::MSG_SOURCE,
    Control::choice(
        &[spec::SAW, spec::SQUARE, spec::PULSE, spec::BITS],
        &texts::MSG_SOURCE_NAMES,
    ),
    Preset::Text(spec::SQUARE),
);
pub static FOLD_OVER: Setting = Setting::new(
    spec::FOLD_OVER,
    texts::MSG_FOLD_OVER,
    Control::Scaled {
        lowest: LEAST_FOLD_OVER,
        highest: MOST_FOLD_OVER,
        unit: texts::MSG_TIMES,
        divisor: FOLD_OVER_DIVISOR,
    },
    Preset::Whole(200),
);
pub static BLUR: Setting = Setting::knob(spec::BLUR, texts::MSG_BLUR, 5);
pub static SHRED: Setting = Setting::knob(spec::SHRED, texts::MSG_SHRED, 5);
pub static SQUELCH: Setting = Setting::on(spec::SQUELCH, texts::MSG_SQUELCH);
pub static LOW_PASS: Setting = Setting::knob(spec::LOW_PASS, texts::MSG_LOW_PASS, 4);
pub static ENVELOPE_ON: Setting = Setting::on(spec::ENVELOPE_ON, texts::MSG_ENVELOPE_ON);
pub static ENVELOPE: Setting = Setting {
    read: Read::Tenths,
    ..Setting::new(
        spec::ENVELOPE,
        texts::MSG_ENVELOPE,
        Control::Zoned {
            highest: KNOB_TOP,
            zones: &[
                Zone::from(0, texts::MSG_POP),
                Zone::from(2, texts::MSG_DECAY),
                Zone::from(6, texts::MSG_SLOW),
                Zone::from(KNOB_TOP, texts::MSG_ON),
            ],
        },
        Preset::Whole(5),
    )
};
pub static ENV_MOD: Setting = Setting {
    read: Read::Tenths,
    ..Setting::new(
        spec::ENV_MOD,
        texts::MSG_ENV_MOD,
        Control::bounded(-KNOB_TOP, KNOB_TOP, synths::MSG_NUMBER_SHOWN),
        Preset::Whole(4),
    )
};

pub static GLITCH_SAW: Part = Part {
    name: spec::GLITCH_SAW,
    shown_name: texts::MSG_GLITCH_SAW_NAME,
    settings: &[
        &MODE,
        &SOURCE,
        &FOLD_OVER,
        &BLUR,
        &SHRED,
        &SQUELCH,
        &LOW_PASS,
        &GRAIN,
        &ENVELOPE_ON,
        &ENVELOPE,
        &ENV_MOD,
    ],
    layout: Layout::Columns(&[
        Column {
            heading: Some(texts::MSG_TONE_HEADING),
            items: &[
                LayoutItem::Setting(&MODE),
                LayoutItem::Setting(&SOURCE),
                LayoutItem::Setting(&FOLD_OVER),
                LayoutItem::Setting(&BLUR),
                LayoutItem::Setting(&SHRED),
                LayoutItem::Setting(&SQUELCH),
                LayoutItem::When(Condition::On(spec::SQUELCH), &LOW_PASS),
                LayoutItem::Setting(&GRAIN),
            ],
        },
        Column {
            heading: Some(texts::MSG_HIT_HEADING),
            items: &[
                LayoutItem::Setting(&ENVELOPE_ON),
                LayoutItem::When(Condition::On(spec::ENVELOPE_ON), &ENVELOPE),
                LayoutItem::When(Condition::On(spec::ENVELOPE_ON), &ENV_MOD),
            ],
        },
    ]),
    starts_on: &[(spec::VOICES, Preset::Whole(1))],
    changes: &[],
    offers: Offers {
        sources: &[spec::OSC],
        destinations: &[
            spec::PITCH,
            spec::FOLD_OVER,
            spec::BLUR,
            spec::SHRED,
            spec::LOW_PASS,
            spec::GRAIN,
            spec::ENVELOPE,
            spec::ENV_MOD,
        ],
    },
    unhooks: &[Unhook::when(
        spec::DISCONNECT_AMP,
        Condition::On(spec::ENVELOPE_ON),
    )],
};
