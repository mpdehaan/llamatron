// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Ultrasawrus: up to 64 stacked saws in stereo, with more an octave up and down, a sub, saturation and a chorus.

mod sound;
mod stack;
pub mod texts;

use llamatron_names::spec;

pub use self::sound::*;
use crate::parts::{Column, Control, Layout, LayoutItem, Offers, Part, Preset, Setting};

pub static SAWS: Setting = Setting::new(
    spec::SAWS,
    texts::MSG_SAWS,
    Control::choice(
        &[
            spec::SEVEN,
            spec::NINE,
            spec::SIXTEEN,
            spec::THIRTY_TWO,
            spec::SIXTY_FOUR,
        ],
        &texts::MSG_SAWS_NAMES,
    ),
    Preset::Text(spec::SIXTY_FOUR),
);
pub static SPREAD: Setting = Setting::percent(spec::SPREAD, texts::MSG_SPREAD, 50);
pub static WIDTH: Setting = Setting::new(
    spec::STEREO_WIDTH,
    texts::MSG_WIDTH,
    Control::choice(
        &[spec::MONO, spec::HALF, spec::WIDE],
        &texts::MSG_WIDTH_NAMES,
    ),
    Preset::Text(spec::WIDE),
);
pub static LOW_CUT: Setting = Setting::off(spec::LOW_CUT, texts::MSG_LOW_CUT);
pub static OCTAVE_UP: Setting = Setting::percent(spec::OCTAVE_UP, texts::MSG_OCTAVE_UP, 0);
pub static OCTAVE_DOWN: Setting = Setting::percent(spec::OCTAVE_DOWN, texts::MSG_OCTAVE_DOWN, 0);
pub static SUB: Setting = Setting::percent(spec::SUB, texts::MSG_SUB, 0);
pub static DRIVE: Setting = Setting::percent(spec::DRIVE, texts::MSG_DRIVE, 0);
pub static CHORUS: Setting = Setting::new(
    spec::CHORUS,
    texts::MSG_CHORUS,
    Control::choice(
        &[spec::OFF, spec::LIGHT, spec::DEEP],
        &texts::MSG_CHORUS_NAMES,
    ),
    Preset::Text(spec::OFF),
);

pub static ULTRASAWRUS: Part = Part {
    name: spec::ULTRASAWRUS,
    shown_name: texts::MSG_ULTRASAWRUS_NAME,
    settings: &[
        &SAWS,
        &SPREAD,
        &WIDTH,
        &LOW_CUT,
        &OCTAVE_UP,
        &OCTAVE_DOWN,
        &SUB,
        &DRIVE,
        &CHORUS,
    ],
    layout: Layout::Columns(&[
        Column {
            heading: Some(texts::MSG_SAWS_HEADING),
            items: &[
                LayoutItem::Setting(&SAWS),
                LayoutItem::Setting(&SPREAD),
                LayoutItem::Setting(&WIDTH),
                LayoutItem::Setting(&LOW_CUT),
            ],
        },
        Column {
            heading: Some(texts::MSG_LAYERS_HEADING),
            items: &[
                LayoutItem::Setting(&OCTAVE_UP),
                LayoutItem::Setting(&OCTAVE_DOWN),
                LayoutItem::Setting(&SUB),
                LayoutItem::Setting(&DRIVE),
                LayoutItem::Setting(&CHORUS),
            ],
        },
    ]),
    starts_on: &[(spec::VOICES, Preset::Whole(8))],
    changes: &[],
    offers: Offers {
        sources: &[spec::OSC],
        destinations: &[
            spec::PITCH,
            spec::SPREAD,
            spec::OCTAVE_UP,
            spec::OCTAVE_DOWN,
            spec::SUB,
            spec::DRIVE,
        ],
    },
    unhooks: &[],
};
