// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asheville: three oscillators of the classic monosynth's panel, each at a footage or an LFO's speed, mixed with
//! noise, ring modulation and feedback, and drifting as its circuit warms.

mod sound;

use llamatron_names::{part_values, spec};

pub use self::sound::*;
use super::{names, texts};
use crate::parts::{
    Column, Condition, Control, Layout, LayoutItem, Offers, Part, Preset, Setting, Unit,
};

pub static MODEL: Setting = Setting::new(
    spec::MODEL,
    texts::MSG_MODEL,
    Control::choice(
        &[spec::CLASSIC, spec::CONTINUOUS],
        &texts::MSG_ASHEVILLE_MODEL_NAMES,
    ),
    Preset::Text(spec::CLASSIC),
);
pub static CHARACTER: Setting = Setting::new(
    spec::CHARACTER,
    texts::MSG_CHARACTER,
    Control::choice(
        &[spec::WARM, spec::COLD_START, spec::WORN],
        &texts::MSG_ASHEVILLE_CHARACTER_NAMES,
    ),
    Preset::Text(spec::WARM),
);
pub static OSC1_SPEED: Setting = Setting {
    shown: Some(texts::MSG_SHORT_SPEED),
    ..Setting::new(
        spec::OSC1_SPEED,
        texts::MSG_OSC1_SPEED,
        Control::choice(
            &[part_values::AUDIO, spec::LOW, spec::MEDIUM, spec::HIGH],
            &texts::MSG_ASHEVILLE_OSC1_SPEED_NAMES,
        ),
        Preset::Text(part_values::AUDIO),
    )
};
pub static OSC1_RATE: Setting = Setting {
    shown: Some(texts::MSG_SHORT_RATE),
    ..Setting::new(
        spec::OSC1_RATE,
        texts::MSG_OSC1_RATE,
        Control::Rate {
            speed: spec::OSC1_SPEED,
        },
        Preset::Whole(74),
    )
};
pub static OSC1_RANGE: Setting = Setting {
    shown: Some(texts::MSG_SHORT_RANGE),
    ..Setting::new(
        spec::OSC1_RANGE,
        texts::MSG_OSC1_RANGE,
        Control::choice(
            &[
                names::FOOTAGE_32,
                names::FOOTAGE_16,
                names::FOOTAGE_8,
                names::FOOTAGE_4,
                names::FOOTAGE_2,
            ],
            &texts::MSG_ASHEVILLE_OSC1_RANGE_NAMES,
        ),
        Preset::Text(names::FOOTAGE_16),
    )
};
pub static OSC1_WAVE: Setting = Setting {
    shown: Some(texts::MSG_SHORT_WAVE),
    ..Setting::new(
        spec::OSC1_WAVE,
        texts::MSG_OSC1_WAVE,
        Control::choice(
            &[
                spec::TRIANGLE,
                spec::SHARK,
                spec::SAW,
                spec::SQUARE,
                spec::WIDE,
                spec::NARROW,
            ],
            &texts::MSG_ASHEVILLE_OSC1_WAVE_NAMES,
        ),
        Preset::Text(spec::SAW),
    )
};
pub static OSC1_SHAPE: Setting = Setting {
    shown: Some(texts::MSG_SHORT_SHAPE),
    ..Setting::percent(spec::OSC1_SHAPE, texts::MSG_OSC1_SHAPE, 33)
};
pub static OSC1_TUNE: Setting = Setting {
    shown: Some(texts::MSG_SHORT_TUNE),
    ..Setting::new(
        spec::OSC1_TUNE,
        texts::MSG_OSC1_TUNE,
        Control::bounded(-2400, 2400, texts::MSG_ASHEVILLE_OSC1_TUNE_UNIT),
        Preset::Whole(0),
    )
};
pub static OSC1_FINE: Setting = Setting {
    shown: Some(texts::MSG_SHORT_FINE),
    ..Setting::new(
        spec::OSC1_FINE,
        texts::MSG_OSC1_FINE,
        Control::gauge(-100, 100, Unit::TenthCents),
        Preset::Whole(0),
    )
};
pub static OSC1_MIX: Setting = Setting {
    shown: Some(texts::MSG_SHORT_MIX),
    ..Setting::percent(spec::OSC1_MIX, texts::MSG_OSC1_MIX, 80)
};
pub static OSC1_SUB: Setting = Setting {
    shown: Some(texts::MSG_SHORT_SUB),
    ..Setting::new(
        spec::OSC1_SUB,
        texts::MSG_OSC1_SUB,
        Control::choice(
            &[spec::OFF, names::SUB_ONE_OCTAVE, names::SUB_TWO_OCTAVES],
            &texts::MSG_ASHEVILLE_OSC1_SUB_NAMES,
        ),
        Preset::Text(spec::OFF),
    )
};
pub static OSC1_ON: Setting = Setting {
    shown: Some(texts::MSG_SHORT_ON),
    ..Setting::on(spec::OSC1_ON, texts::MSG_OSC1_ON)
};
pub static OSC2_SPEED: Setting = Setting {
    shown: Some(texts::MSG_SHORT_SPEED),
    ..Setting::new(
        spec::OSC2_SPEED,
        texts::MSG_OSC2_SPEED,
        Control::choice(
            &[part_values::AUDIO, spec::LOW, spec::MEDIUM, spec::HIGH],
            &texts::MSG_ASHEVILLE_OSC2_SPEED_NAMES,
        ),
        Preset::Text(part_values::AUDIO),
    )
};
pub static OSC2_RATE: Setting = Setting {
    shown: Some(texts::MSG_SHORT_RATE),
    ..Setting::new(
        spec::OSC2_RATE,
        texts::MSG_OSC2_RATE,
        Control::Rate {
            speed: spec::OSC2_SPEED,
        },
        Preset::Whole(74),
    )
};
pub static OSC2_RANGE: Setting = Setting {
    shown: Some(texts::MSG_SHORT_RANGE),
    ..Setting::new(
        spec::OSC2_RANGE,
        texts::MSG_OSC2_RANGE,
        Control::choice(
            &[
                names::FOOTAGE_32,
                names::FOOTAGE_16,
                names::FOOTAGE_8,
                names::FOOTAGE_4,
                names::FOOTAGE_2,
            ],
            &texts::MSG_ASHEVILLE_OSC2_RANGE_NAMES,
        ),
        Preset::Text(names::FOOTAGE_16),
    )
};
pub static OSC2_WAVE: Setting = Setting {
    shown: Some(texts::MSG_SHORT_WAVE),
    ..Setting::new(
        spec::OSC2_WAVE,
        texts::MSG_OSC2_WAVE,
        Control::choice(
            &[
                spec::TRIANGLE,
                spec::SHARK,
                spec::SAW,
                spec::SQUARE,
                spec::WIDE,
                spec::NARROW,
            ],
            &texts::MSG_ASHEVILLE_OSC2_WAVE_NAMES,
        ),
        Preset::Text(spec::SAW),
    )
};
pub static OSC2_SHAPE: Setting = Setting {
    shown: Some(texts::MSG_SHORT_SHAPE),
    ..Setting::percent(spec::OSC2_SHAPE, texts::MSG_OSC2_SHAPE, 33)
};
pub static OSC2_TUNE: Setting = Setting {
    shown: Some(texts::MSG_SHORT_TUNE),
    ..Setting::new(
        spec::OSC2_TUNE,
        texts::MSG_OSC2_TUNE,
        Control::bounded(-2400, 2400, texts::MSG_ASHEVILLE_OSC2_TUNE_UNIT),
        Preset::Whole(8),
    )
};
pub static OSC2_FINE: Setting = Setting {
    shown: Some(texts::MSG_SHORT_FINE),
    ..Setting::new(
        spec::OSC2_FINE,
        texts::MSG_OSC2_FINE,
        Control::gauge(-100, 100, Unit::TenthCents),
        Preset::Whole(0),
    )
};
pub static OSC2_MIX: Setting = Setting {
    shown: Some(texts::MSG_SHORT_MIX),
    ..Setting::percent(spec::OSC2_MIX, texts::MSG_OSC2_MIX, 60)
};
pub static OSC2_SUB: Setting = Setting {
    shown: Some(texts::MSG_SHORT_SUB),
    ..Setting::new(
        spec::OSC2_SUB,
        texts::MSG_OSC2_SUB,
        Control::choice(
            &[spec::OFF, names::SUB_ONE_OCTAVE, names::SUB_TWO_OCTAVES],
            &texts::MSG_ASHEVILLE_OSC2_SUB_NAMES,
        ),
        Preset::Text(spec::OFF),
    )
};
pub static OSC2_ON: Setting = Setting {
    shown: Some(texts::MSG_SHORT_ON),
    ..Setting::on(spec::OSC2_ON, texts::MSG_OSC2_ON)
};
pub static OSC3_SPEED: Setting = Setting {
    shown: Some(texts::MSG_SHORT_SPEED),
    ..Setting::new(
        spec::OSC3_SPEED,
        texts::MSG_OSC3_SPEED,
        Control::choice(
            &[part_values::AUDIO, spec::LOW, spec::MEDIUM, spec::HIGH],
            &texts::MSG_ASHEVILLE_OSC3_SPEED_NAMES,
        ),
        Preset::Text(part_values::AUDIO),
    )
};
pub static OSC3_RATE: Setting = Setting {
    shown: Some(texts::MSG_SHORT_RATE),
    ..Setting::new(
        spec::OSC3_RATE,
        texts::MSG_OSC3_RATE,
        Control::Rate {
            speed: spec::OSC3_SPEED,
        },
        Preset::Whole(74),
    )
};
pub static OSC3_RANGE: Setting = Setting {
    shown: Some(texts::MSG_SHORT_RANGE),
    ..Setting::new(
        spec::OSC3_RANGE,
        texts::MSG_OSC3_RANGE,
        Control::choice(
            &[
                spec::LO,
                names::FOOTAGE_32,
                names::FOOTAGE_16,
                names::FOOTAGE_8,
                names::FOOTAGE_4,
                names::FOOTAGE_2,
            ],
            &texts::MSG_ASHEVILLE_OSC3_RANGE_NAMES,
        ),
        Preset::Text(names::FOOTAGE_32),
    )
};
pub static OSC3_WAVE: Setting = Setting {
    shown: Some(texts::MSG_SHORT_WAVE),
    ..Setting::new(
        spec::OSC3_WAVE,
        texts::MSG_OSC3_WAVE,
        Control::choice(
            &[
                spec::TRIANGLE,
                spec::REVERSE_SAW,
                spec::SAW,
                spec::SQUARE,
                spec::WIDE,
                spec::NARROW,
            ],
            &texts::MSG_ASHEVILLE_OSC3_WAVE_NAMES,
        ),
        Preset::Text(spec::SQUARE),
    )
};
pub static OSC3_SHAPE: Setting = Setting {
    shown: Some(texts::MSG_SHORT_SHAPE),
    ..Setting::percent(spec::OSC3_SHAPE, texts::MSG_OSC3_SHAPE, 33)
};
pub static OSC3_TUNE: Setting = Setting {
    shown: Some(texts::MSG_SHORT_TUNE),
    ..Setting::new(
        spec::OSC3_TUNE,
        texts::MSG_OSC3_TUNE,
        Control::bounded(-2400, 2400, texts::MSG_ASHEVILLE_OSC3_TUNE_UNIT),
        Preset::Whole(-5),
    )
};
pub static OSC3_FINE: Setting = Setting {
    shown: Some(texts::MSG_SHORT_FINE),
    ..Setting::new(
        spec::OSC3_FINE,
        texts::MSG_OSC3_FINE,
        Control::gauge(-100, 100, Unit::TenthCents),
        Preset::Whole(0),
    )
};
pub static OSC3_MIX: Setting = Setting {
    shown: Some(texts::MSG_SHORT_MIX),
    ..Setting::percent(spec::OSC3_MIX, texts::MSG_OSC3_MIX, 50)
};
pub static OSC3_SUB: Setting = Setting {
    shown: Some(texts::MSG_SHORT_SUB),
    ..Setting::new(
        spec::OSC3_SUB,
        texts::MSG_OSC3_SUB,
        Control::choice(
            &[spec::OFF, names::SUB_ONE_OCTAVE, names::SUB_TWO_OCTAVES],
            &texts::MSG_ASHEVILLE_OSC3_SUB_NAMES,
        ),
        Preset::Text(spec::OFF),
    )
};
pub static OSC3_ON: Setting = Setting {
    shown: Some(texts::MSG_SHORT_ON),
    ..Setting::on(spec::OSC3_ON, texts::MSG_OSC3_ON)
};
pub static NOISE_LEVEL: Setting = Setting::percent(spec::NOISE_LEVEL, texts::MSG_NOISE_LEVEL, 0);
pub static RING: Setting = Setting::percent(spec::RING, texts::MSG_RING, 0);
pub static TUNE_SNAP: Setting = Setting::off(spec::TUNE_SNAP, texts::MSG_TUNE_SNAP);
pub static DRIFT: Setting = Setting::percent(spec::DRIFT, texts::MSG_DRIFT, 30);
pub static FEEDBACK_ON: Setting = Setting::off(spec::FEEDBACK_ON, texts::MSG_FEEDBACK_ON);
pub static FEEDBACK: Setting = Setting::percent(spec::FEEDBACK, texts::MSG_FEEDBACK, 0);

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
                LayoutItem::When(
                    Condition::IsNot(spec::OSC1_SPEED, part_values::AUDIO),
                    &OSC1_RATE,
                ),
                LayoutItem::When(
                    Condition::Is(spec::OSC1_SPEED, part_values::AUDIO),
                    &OSC1_RANGE,
                ),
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
                LayoutItem::When(
                    Condition::IsNot(spec::OSC2_SPEED, part_values::AUDIO),
                    &OSC2_RATE,
                ),
                LayoutItem::When(
                    Condition::Is(spec::OSC2_SPEED, part_values::AUDIO),
                    &OSC2_RANGE,
                ),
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
                LayoutItem::When(
                    Condition::IsNot(spec::OSC3_SPEED, part_values::AUDIO),
                    &OSC3_RATE,
                ),
                LayoutItem::When(
                    Condition::Is(spec::OSC3_SPEED, part_values::AUDIO),
                    &OSC3_RANGE,
                ),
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
