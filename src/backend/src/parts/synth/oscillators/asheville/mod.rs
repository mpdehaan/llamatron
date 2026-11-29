// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asheville: three oscillators of the classic monosynth's panel, each at a footage or an LFO's speed, mixed with
//! noise, ring modulation and feedback, and drifting as its circuit warms.

mod sound;

use llamatron_names::{spec, words};

pub use self::sound::*;
use super::{names, texts};
use crate::parts::{
    Column, Condition, Control, Layout, LayoutItem, Offers, Part, Preset, Read, Setting, Unit,
};

pub static MODEL: Setting = Setting {
    key: spec::MODEL,
    label: texts::MSG_MODEL,
    shown: None,
    control: Control::Choice {
        choices: &[spec::CLASSIC, spec::CONTINUOUS],
        names: &texts::MSG_ASHEVILLE_MODEL_NAMES,
    },
    default: Preset::Text(spec::CLASSIC),
    read: Read::AsWritten,
};
pub static CHARACTER: Setting = Setting {
    key: spec::CHARACTER,
    label: texts::MSG_CHARACTER,
    shown: None,
    control: Control::Choice {
        choices: &[spec::WARM, spec::COLD_START, spec::WORN],
        names: &texts::MSG_ASHEVILLE_CHARACTER_NAMES,
    },
    default: Preset::Text(spec::WARM),
    read: Read::AsWritten,
};
pub static OSC1_SPEED: Setting = Setting {
    key: spec::OSC1_SPEED,
    label: texts::MSG_OSC1_SPEED,
    shown: Some(texts::MSG_SHORT_SPEED),
    control: Control::Choice {
        choices: &[words::AUDIO, spec::LOW, spec::MEDIUM, spec::HIGH],
        names: &texts::MSG_ASHEVILLE_OSC1_SPEED_NAMES,
    },
    default: Preset::Text(words::AUDIO),
    read: Read::AsWritten,
};
pub static OSC1_RATE: Setting = Setting {
    key: spec::OSC1_RATE,
    label: texts::MSG_OSC1_RATE,
    shown: Some(texts::MSG_SHORT_RATE),
    control: Control::Rate {
        speed: spec::OSC1_SPEED,
    },
    default: Preset::Whole(74),
    read: Read::AsWritten,
};
pub static OSC1_RANGE: Setting = Setting {
    key: spec::OSC1_RANGE,
    label: texts::MSG_OSC1_RANGE,
    shown: Some(texts::MSG_SHORT_RANGE),
    control: Control::Choice {
        choices: &[
            names::FOOTAGE_32,
            names::FOOTAGE_16,
            names::FOOTAGE_8,
            names::FOOTAGE_4,
            names::FOOTAGE_2,
        ],
        names: &texts::MSG_ASHEVILLE_OSC1_RANGE_NAMES,
    },
    default: Preset::Text(names::FOOTAGE_16),
    read: Read::AsWritten,
};
pub static OSC1_WAVE: Setting = Setting {
    key: spec::OSC1_WAVE,
    label: texts::MSG_OSC1_WAVE,
    shown: Some(texts::MSG_SHORT_WAVE),
    control: Control::Choice {
        choices: &[
            spec::TRIANGLE,
            spec::SHARK,
            spec::SAW,
            spec::SQUARE,
            spec::WIDE,
            spec::NARROW,
        ],
        names: &texts::MSG_ASHEVILLE_OSC1_WAVE_NAMES,
    },
    default: Preset::Text(spec::SAW),
    read: Read::AsWritten,
};
pub static OSC1_SHAPE: Setting = Setting {
    key: spec::OSC1_SHAPE,
    label: texts::MSG_OSC1_SHAPE,
    shown: Some(texts::MSG_SHORT_SHAPE),
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(33),
    read: Read::Fraction,
};
pub static OSC1_TUNE: Setting = Setting {
    key: spec::OSC1_TUNE,
    label: texts::MSG_OSC1_TUNE,
    shown: Some(texts::MSG_SHORT_TUNE),
    control: Control::Bounded {
        lowest: -2400,
        highest: 2400,
        unit: texts::MSG_ASHEVILLE_OSC1_TUNE_UNIT,
        zero: None,
    },
    default: Preset::Whole(0),
    read: Read::AsWritten,
};
pub static OSC1_FINE: Setting = Setting {
    key: spec::OSC1_FINE,
    label: texts::MSG_OSC1_FINE,
    shown: Some(texts::MSG_SHORT_FINE),
    control: Control::Gauge {
        lowest: -100,
        highest: 100,
        unit: Unit::TenthCents,
    },
    default: Preset::Whole(0),
    read: Read::AsWritten,
};
pub static OSC1_MIX: Setting = Setting {
    key: spec::OSC1_MIX,
    label: texts::MSG_OSC1_MIX,
    shown: Some(texts::MSG_SHORT_MIX),
    control: Control::Bounded {
        lowest: 0,
        highest: 10,
        unit: texts::MSG_ASHEVILLE_OSC1_MIX_UNIT,
        zero: None,
    },
    default: Preset::Whole(8),
    read: Read::Tenths,
};
pub static OSC1_SUB: Setting = Setting {
    key: spec::OSC1_SUB,
    label: texts::MSG_OSC1_SUB,
    shown: Some(texts::MSG_SHORT_SUB),
    control: Control::Choice {
        choices: &[spec::OFF, names::SUB_ONE_OCTAVE, names::SUB_TWO_OCTAVES],
        names: &texts::MSG_ASHEVILLE_OSC1_SUB_NAMES,
    },
    default: Preset::Text(spec::OFF),
    read: Read::AsWritten,
};
pub static OSC1_ON: Setting = Setting {
    key: spec::OSC1_ON,
    label: texts::MSG_OSC1_ON,
    shown: Some(texts::MSG_SHORT_ON),
    control: Control::Toggle,
    default: Preset::Flag(true),
    read: Read::AsWritten,
};
pub static OSC2_SPEED: Setting = Setting {
    key: spec::OSC2_SPEED,
    label: texts::MSG_OSC2_SPEED,
    shown: Some(texts::MSG_SHORT_SPEED),
    control: Control::Choice {
        choices: &[words::AUDIO, spec::LOW, spec::MEDIUM, spec::HIGH],
        names: &texts::MSG_ASHEVILLE_OSC2_SPEED_NAMES,
    },
    default: Preset::Text(words::AUDIO),
    read: Read::AsWritten,
};
pub static OSC2_RATE: Setting = Setting {
    key: spec::OSC2_RATE,
    label: texts::MSG_OSC2_RATE,
    shown: Some(texts::MSG_SHORT_RATE),
    control: Control::Rate {
        speed: spec::OSC2_SPEED,
    },
    default: Preset::Whole(74),
    read: Read::AsWritten,
};
pub static OSC2_RANGE: Setting = Setting {
    key: spec::OSC2_RANGE,
    label: texts::MSG_OSC2_RANGE,
    shown: Some(texts::MSG_SHORT_RANGE),
    control: Control::Choice {
        choices: &[
            names::FOOTAGE_32,
            names::FOOTAGE_16,
            names::FOOTAGE_8,
            names::FOOTAGE_4,
            names::FOOTAGE_2,
        ],
        names: &texts::MSG_ASHEVILLE_OSC2_RANGE_NAMES,
    },
    default: Preset::Text(names::FOOTAGE_16),
    read: Read::AsWritten,
};
pub static OSC2_WAVE: Setting = Setting {
    key: spec::OSC2_WAVE,
    label: texts::MSG_OSC2_WAVE,
    shown: Some(texts::MSG_SHORT_WAVE),
    control: Control::Choice {
        choices: &[
            spec::TRIANGLE,
            spec::SHARK,
            spec::SAW,
            spec::SQUARE,
            spec::WIDE,
            spec::NARROW,
        ],
        names: &texts::MSG_ASHEVILLE_OSC2_WAVE_NAMES,
    },
    default: Preset::Text(spec::SAW),
    read: Read::AsWritten,
};
pub static OSC2_SHAPE: Setting = Setting {
    key: spec::OSC2_SHAPE,
    label: texts::MSG_OSC2_SHAPE,
    shown: Some(texts::MSG_SHORT_SHAPE),
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(33),
    read: Read::Fraction,
};
pub static OSC2_TUNE: Setting = Setting {
    key: spec::OSC2_TUNE,
    label: texts::MSG_OSC2_TUNE,
    shown: Some(texts::MSG_SHORT_TUNE),
    control: Control::Bounded {
        lowest: -2400,
        highest: 2400,
        unit: texts::MSG_ASHEVILLE_OSC2_TUNE_UNIT,
        zero: None,
    },
    default: Preset::Whole(8),
    read: Read::AsWritten,
};
pub static OSC2_FINE: Setting = Setting {
    key: spec::OSC2_FINE,
    label: texts::MSG_OSC2_FINE,
    shown: Some(texts::MSG_SHORT_FINE),
    control: Control::Gauge {
        lowest: -100,
        highest: 100,
        unit: Unit::TenthCents,
    },
    default: Preset::Whole(0),
    read: Read::AsWritten,
};
pub static OSC2_MIX: Setting = Setting {
    key: spec::OSC2_MIX,
    label: texts::MSG_OSC2_MIX,
    shown: Some(texts::MSG_SHORT_MIX),
    control: Control::Bounded {
        lowest: 0,
        highest: 10,
        unit: texts::MSG_ASHEVILLE_OSC2_MIX_UNIT,
        zero: None,
    },
    default: Preset::Whole(6),
    read: Read::Tenths,
};
pub static OSC2_SUB: Setting = Setting {
    key: spec::OSC2_SUB,
    label: texts::MSG_OSC2_SUB,
    shown: Some(texts::MSG_SHORT_SUB),
    control: Control::Choice {
        choices: &[spec::OFF, names::SUB_ONE_OCTAVE, names::SUB_TWO_OCTAVES],
        names: &texts::MSG_ASHEVILLE_OSC2_SUB_NAMES,
    },
    default: Preset::Text(spec::OFF),
    read: Read::AsWritten,
};
pub static OSC2_ON: Setting = Setting {
    key: spec::OSC2_ON,
    label: texts::MSG_OSC2_ON,
    shown: Some(texts::MSG_SHORT_ON),
    control: Control::Toggle,
    default: Preset::Flag(true),
    read: Read::AsWritten,
};
pub static OSC3_SPEED: Setting = Setting {
    key: spec::OSC3_SPEED,
    label: texts::MSG_OSC3_SPEED,
    shown: Some(texts::MSG_SHORT_SPEED),
    control: Control::Choice {
        choices: &[words::AUDIO, spec::LOW, spec::MEDIUM, spec::HIGH],
        names: &texts::MSG_ASHEVILLE_OSC3_SPEED_NAMES,
    },
    default: Preset::Text(words::AUDIO),
    read: Read::AsWritten,
};
pub static OSC3_RATE: Setting = Setting {
    key: spec::OSC3_RATE,
    label: texts::MSG_OSC3_RATE,
    shown: Some(texts::MSG_SHORT_RATE),
    control: Control::Rate {
        speed: spec::OSC3_SPEED,
    },
    default: Preset::Whole(74),
    read: Read::AsWritten,
};
pub static OSC3_RANGE: Setting = Setting {
    key: spec::OSC3_RANGE,
    label: texts::MSG_OSC3_RANGE,
    shown: Some(texts::MSG_SHORT_RANGE),
    control: Control::Choice {
        choices: &[
            spec::LO,
            names::FOOTAGE_32,
            names::FOOTAGE_16,
            names::FOOTAGE_8,
            names::FOOTAGE_4,
            names::FOOTAGE_2,
        ],
        names: &texts::MSG_ASHEVILLE_OSC3_RANGE_NAMES,
    },
    default: Preset::Text(names::FOOTAGE_32),
    read: Read::AsWritten,
};
pub static OSC3_WAVE: Setting = Setting {
    key: spec::OSC3_WAVE,
    label: texts::MSG_OSC3_WAVE,
    shown: Some(texts::MSG_SHORT_WAVE),
    control: Control::Choice {
        choices: &[
            spec::TRIANGLE,
            spec::REVERSE_SAW,
            spec::SAW,
            spec::SQUARE,
            spec::WIDE,
            spec::NARROW,
        ],
        names: &texts::MSG_ASHEVILLE_OSC3_WAVE_NAMES,
    },
    default: Preset::Text(spec::SQUARE),
    read: Read::AsWritten,
};
pub static OSC3_SHAPE: Setting = Setting {
    key: spec::OSC3_SHAPE,
    label: texts::MSG_OSC3_SHAPE,
    shown: Some(texts::MSG_SHORT_SHAPE),
    control: Control::Gauge {
        lowest: 0,
        highest: 100,
        unit: Unit::Percent,
    },
    default: Preset::Whole(33),
    read: Read::Fraction,
};
pub static OSC3_TUNE: Setting = Setting {
    key: spec::OSC3_TUNE,
    label: texts::MSG_OSC3_TUNE,
    shown: Some(texts::MSG_SHORT_TUNE),
    control: Control::Bounded {
        lowest: -2400,
        highest: 2400,
        unit: texts::MSG_ASHEVILLE_OSC3_TUNE_UNIT,
        zero: None,
    },
    default: Preset::Whole(-5),
    read: Read::AsWritten,
};
pub static OSC3_FINE: Setting = Setting {
    key: spec::OSC3_FINE,
    label: texts::MSG_OSC3_FINE,
    shown: Some(texts::MSG_SHORT_FINE),
    control: Control::Gauge {
        lowest: -100,
        highest: 100,
        unit: Unit::TenthCents,
    },
    default: Preset::Whole(0),
    read: Read::AsWritten,
};
pub static OSC3_MIX: Setting = Setting {
    key: spec::OSC3_MIX,
    label: texts::MSG_OSC3_MIX,
    shown: Some(texts::MSG_SHORT_MIX),
    control: Control::Bounded {
        lowest: 0,
        highest: 10,
        unit: texts::MSG_ASHEVILLE_OSC3_MIX_UNIT,
        zero: None,
    },
    default: Preset::Whole(5),
    read: Read::Tenths,
};
pub static OSC3_SUB: Setting = Setting {
    key: spec::OSC3_SUB,
    label: texts::MSG_OSC3_SUB,
    shown: Some(texts::MSG_SHORT_SUB),
    control: Control::Choice {
        choices: &[spec::OFF, names::SUB_ONE_OCTAVE, names::SUB_TWO_OCTAVES],
        names: &texts::MSG_ASHEVILLE_OSC3_SUB_NAMES,
    },
    default: Preset::Text(spec::OFF),
    read: Read::AsWritten,
};
pub static OSC3_ON: Setting = Setting {
    key: spec::OSC3_ON,
    label: texts::MSG_OSC3_ON,
    shown: Some(texts::MSG_SHORT_ON),
    control: Control::Toggle,
    default: Preset::Flag(true),
    read: Read::AsWritten,
};
pub static NOISE_LEVEL: Setting = Setting {
    key: spec::NOISE_LEVEL,
    label: texts::MSG_NOISE_LEVEL,
    shown: None,
    control: Control::Bounded {
        lowest: 0,
        highest: 10,
        unit: texts::MSG_ASHEVILLE_NOISE_LEVEL_UNIT,
        zero: None,
    },
    default: Preset::Whole(0),
    read: Read::Tenths,
};
pub static RING: Setting = Setting {
    key: spec::RING,
    label: texts::MSG_RING,
    shown: None,
    control: Control::Bounded {
        lowest: 0,
        highest: 10,
        unit: texts::MSG_ASHEVILLE_RING_UNIT,
        zero: None,
    },
    default: Preset::Whole(0),
    read: Read::Tenths,
};
pub static TUNE_SNAP: Setting = Setting {
    key: spec::TUNE_SNAP,
    label: texts::MSG_TUNE_SNAP,
    shown: None,
    control: Control::Toggle,
    default: Preset::Flag(false),
    read: Read::AsWritten,
};
pub static DRIFT: Setting = Setting {
    key: spec::DRIFT,
    label: texts::MSG_DRIFT,
    shown: None,
    control: Control::Bounded {
        lowest: 0,
        highest: 10,
        unit: texts::MSG_ASHEVILLE_DRIFT_UNIT,
        zero: None,
    },
    default: Preset::Whole(3),
    read: Read::Tenths,
};
pub static FEEDBACK_ON: Setting = Setting {
    key: spec::FEEDBACK_ON,
    label: texts::MSG_FEEDBACK_ON,
    shown: None,
    control: Control::Toggle,
    default: Preset::Flag(false),
    read: Read::AsWritten,
};
pub static FEEDBACK: Setting = Setting {
    key: spec::FEEDBACK,
    label: texts::MSG_FEEDBACK,
    shown: None,
    control: Control::Bounded {
        lowest: 0,
        highest: 10,
        unit: texts::MSG_ASHEVILLE_FEEDBACK_UNIT,
        zero: None,
    },
    default: Preset::Whole(0),
    read: Read::Tenths,
};

pub static ASHEVILLE: Part = Part {
    name: spec::ASHEVILLE,
    shown_name: texts::MSG_ASHEVILLE_NAME,
    settings: &[
        &MODEL,
        &CHARACTER,
        &OSC1_SPEED,
        &OSC1_RATE,
        &OSC1_RANGE,
        &OSC1_WAVE,
        &OSC1_SHAPE,
        &OSC1_TUNE,
        &OSC1_FINE,
        &OSC1_MIX,
        &OSC1_SUB,
        &OSC1_ON,
        &OSC2_SPEED,
        &OSC2_RATE,
        &OSC2_RANGE,
        &OSC2_WAVE,
        &OSC2_SHAPE,
        &OSC2_TUNE,
        &OSC2_FINE,
        &OSC2_MIX,
        &OSC2_SUB,
        &OSC2_ON,
        &OSC3_SPEED,
        &OSC3_RATE,
        &OSC3_RANGE,
        &OSC3_WAVE,
        &OSC3_SHAPE,
        &OSC3_TUNE,
        &OSC3_FINE,
        &OSC3_MIX,
        &OSC3_SUB,
        &OSC3_ON,
        &NOISE_LEVEL,
        &RING,
        &TUNE_SNAP,
        &DRIFT,
        &FEEDBACK_ON,
        &FEEDBACK,
    ],
    layout: Layout::Columns(&[
        Column {
            heading: Some(texts::MSG_OSC1_HEADING),
            items: &[
                LayoutItem::Setting(&OSC1_SPEED),
                // At the Audio speed the oscillator plays the note at its Range; at an LFO's it runs at its Rate.
                LayoutItem::When(Condition::IsNot(spec::OSC1_SPEED, words::AUDIO), &OSC1_RATE),
                LayoutItem::When(Condition::Is(spec::OSC1_SPEED, words::AUDIO), &OSC1_RANGE),
                // The Classic model's oscillators have a Wave, the Continuous model's a Shape in its place.
                LayoutItem::When(Condition::IsNot(spec::MODEL, spec::CONTINUOUS), &OSC1_WAVE),
                LayoutItem::When(Condition::Is(spec::MODEL, spec::CONTINUOUS), &OSC1_SHAPE),
                LayoutItem::Setting(&OSC1_TUNE),
                LayoutItem::Setting(&OSC1_FINE),
                LayoutItem::Setting(&OSC1_MIX),
                LayoutItem::Setting(&OSC1_SUB),
                LayoutItem::Setting(&OSC1_ON),
            ],
        },
        Column {
            heading: Some(texts::MSG_OSC2_HEADING),
            items: &[
                LayoutItem::Setting(&OSC2_SPEED),
                // At the Audio speed the oscillator plays the note at its Range; at an LFO's it runs at its Rate.
                LayoutItem::When(Condition::IsNot(spec::OSC2_SPEED, words::AUDIO), &OSC2_RATE),
                LayoutItem::When(Condition::Is(spec::OSC2_SPEED, words::AUDIO), &OSC2_RANGE),
                // The Classic model's oscillators have a Wave, the Continuous model's a Shape in its place.
                LayoutItem::When(Condition::IsNot(spec::MODEL, spec::CONTINUOUS), &OSC2_WAVE),
                LayoutItem::When(Condition::Is(spec::MODEL, spec::CONTINUOUS), &OSC2_SHAPE),
                LayoutItem::Setting(&OSC2_TUNE),
                LayoutItem::Setting(&OSC2_FINE),
                LayoutItem::Setting(&OSC2_MIX),
                LayoutItem::Setting(&OSC2_SUB),
                LayoutItem::Setting(&OSC2_ON),
            ],
        },
        Column {
            heading: Some(texts::MSG_OSC3_HEADING),
            items: &[
                LayoutItem::Setting(&OSC3_SPEED),
                // At the Audio speed the oscillator plays the note at its Range; at an LFO's it runs at its Rate.
                LayoutItem::When(Condition::IsNot(spec::OSC3_SPEED, words::AUDIO), &OSC3_RATE),
                LayoutItem::When(Condition::Is(spec::OSC3_SPEED, words::AUDIO), &OSC3_RANGE),
                // The Classic model's oscillators have a Wave, the Continuous model's a Shape in its place.
                LayoutItem::When(Condition::IsNot(spec::MODEL, spec::CONTINUOUS), &OSC3_WAVE),
                LayoutItem::When(Condition::Is(spec::MODEL, spec::CONTINUOUS), &OSC3_SHAPE),
                LayoutItem::Setting(&OSC3_TUNE),
                LayoutItem::Setting(&OSC3_FINE),
                LayoutItem::Setting(&OSC3_MIX),
                LayoutItem::Setting(&OSC3_SUB),
                LayoutItem::Setting(&OSC3_ON),
            ],
        },
        // The panel's own settings stand after the oscillators, under the part's own heading.
        Column {
            heading: None,
            items: &[
                LayoutItem::Setting(&MODEL),
                LayoutItem::Setting(&CHARACTER),
                LayoutItem::Setting(&NOISE_LEVEL),
                LayoutItem::Setting(&RING),
                LayoutItem::Setting(&TUNE_SNAP),
                LayoutItem::Setting(&DRIFT),
                LayoutItem::Setting(&FEEDBACK_ON),
                LayoutItem::Setting(&FEEDBACK),
            ],
        },
    ]),
    starts_on: &[],
    changes: &[],
    // Each of the three oscillators, to read and to move, in place of one oscillator's.
    offers: Offers {
        sources: &[spec::OSC1, spec::OSC2, spec::OSC3],
        destinations: &[
            spec::OSC1_PITCH,
            spec::OSC1_PULSE_WIDTH,
            spec::OSC1_DETUNE,
            spec::OSC1_FINE,
            spec::OSC2_PITCH,
            spec::OSC2_PULSE_WIDTH,
            spec::OSC2_DETUNE,
            spec::OSC2_FINE,
            spec::OSC3_PITCH,
            spec::OSC3_PULSE_WIDTH,
            spec::OSC3_DETUNE,
            spec::OSC3_FINE,
            spec::OSC1_MIX,
            spec::OSC2_MIX,
            spec::OSC3_MIX,
        ],
    },
    unhooks: &[],
};
