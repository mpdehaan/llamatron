// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asheville: three oscillators of the classic monosynth's panel, each at a footage or an LFO's speed, mixed with
//! noise, ring modulation and feedback, and drifting as its circuit warms.

pub mod oscillator;
pub mod preset;
pub mod settings;
mod sound;

use llamatron_core::editing::word::ClosedSet;

use self::oscillator::AshevilleSpeed;
use self::settings::AshevilleModel;
pub use self::sound::*;
use super::text;
use crate::constants::spec;
use crate::synth::constants::part_values;
use crate::{Control, Layout, MatrixOffers, Part, Preset, Setting, StepFormat, Unit};

/// The footages Osc 1 and Osc 2 offer, each a pipe's length in feet, and Osc 3's, which offers its low range, LO, as
/// 0, first.
const FOOTAGES: [i64; 5] = [32, 16, 8, 4, 2];
const LOW_RANGE_FOOTAGES: [i64; 6] = [LOW_RANGE, 32, 16, 8, 4, 2];
/// Osc 3's low range, for an LFO, stored as 0 among the footages.
pub(super) const LOW_RANGE: i64 = 0;
/// The octaves a sub falls under its oscillator, none first.
const SUB_OCTAVES: [i64; 3] = [NO_SUB, 1, 2];
const NO_SUB: i64 = 0;

pub static MODEL: Setting = Setting::new(
    spec::MODEL,
    text::MSG_MODEL,
    Control::choice(AshevilleModel::WORDS, &text::MSG_ASHEVILLE_MODEL_NAMES),
    Preset::Text(spec::CLASSIC),
);
pub static CHARACTER: Setting = Setting::new(
    spec::CHARACTER,
    text::MSG_CHARACTER,
    Control::choice(Character::WORDS, &text::MSG_ASHEVILLE_CHARACTER_NAMES),
    Preset::Text(spec::WARM),
);
pub static OSC1_SPEED: Setting = Setting {
    shown: Some(text::MSG_SHORT_SPEED),
    ..Setting::new(
        spec::OSC1_SPEED,
        text::MSG_OSC1_SPEED,
        Control::choice(AshevilleSpeed::WORDS, &text::MSG_ASHEVILLE_OSC1_SPEED_NAMES),
        Preset::Text(part_values::AUDIO),
    )
};
pub static OSC1_RATE: Setting = Setting {
    shown: Some(text::MSG_SHORT_RATE),
    ..Setting::new(
        spec::OSC1_RATE,
        text::MSG_OSC1_RATE,
        Control::Rate { speed: spec::OSC1_SPEED },
        Preset::Whole(74),
    )
};
pub static OSC1_RANGE: Setting = Setting {
    shown: Some(text::MSG_SHORT_RANGE),
    ..Setting::new(
        spec::OSC1_RANGE,
        text::MSG_OSC1_RANGE,
        Control::Steps { values: &FOOTAGES, format: StepFormat::Footage },
        Preset::Whole(16),
    )
};
pub static OSC1_WAVE: Setting = Setting {
    shown: Some(text::MSG_SHORT_WAVE),
    ..Setting::new(
        spec::OSC1_WAVE,
        text::MSG_OSC1_WAVE,
        Control::choice(
            &[spec::TRIANGLE, spec::SHARK, spec::SAW, spec::SQUARE, spec::WIDE, spec::NARROW],
            &text::MSG_ASHEVILLE_OSC1_WAVE_NAMES,
        ),
        Preset::Text(spec::SAW),
    )
};
pub static OSC1_SHAPE: Setting = Setting {
    shown: Some(text::MSG_SHORT_SHAPE),
    ..Setting::percent(spec::OSC1_SHAPE, text::MSG_OSC1_SHAPE, 33)
};
pub static OSC1_TUNE: Setting = Setting {
    shown: Some(text::MSG_SHORT_TUNE),
    ..Setting::new(
        spec::OSC1_TUNE,
        text::MSG_OSC1_TUNE,
        Control::bounded(-2400, 2400, text::MSG_ASHEVILLE_OSC1_TUNE_UNIT),
        Preset::Whole(0),
    )
};
pub static OSC1_FINE: Setting = Setting {
    shown: Some(text::MSG_SHORT_FINE),
    ..Setting::new(
        spec::OSC1_FINE,
        text::MSG_OSC1_FINE,
        Control::gauge(-100, 100, Unit::TenthCents),
        Preset::Whole(0),
    )
};
pub static OSC1_MIX: Setting = Setting {
    shown: Some(text::MSG_SHORT_MIX),
    ..Setting::percent(spec::OSC1_MIX, text::MSG_OSC1_MIX, 80)
};
pub static OSC1_SUB: Setting = Setting {
    shown: Some(text::MSG_SHORT_SUB),
    ..Setting::new(
        spec::OSC1_SUB,
        text::MSG_OSC1_SUB,
        Control::Steps { values: &SUB_OCTAVES, format: StepFormat::SubOctaves },
        Preset::Whole(NO_SUB),
    )
};
pub static OSC1_ON: Setting =
    Setting { shown: Some(text::MSG_SHORT_ON), ..Setting::on(spec::OSC1_ON, text::MSG_OSC1_ON) };
pub static OSC2_SPEED: Setting = Setting {
    shown: Some(text::MSG_SHORT_SPEED),
    ..Setting::new(
        spec::OSC2_SPEED,
        text::MSG_OSC2_SPEED,
        Control::choice(AshevilleSpeed::WORDS, &text::MSG_ASHEVILLE_OSC2_SPEED_NAMES),
        Preset::Text(part_values::AUDIO),
    )
};
pub static OSC2_RATE: Setting = Setting {
    shown: Some(text::MSG_SHORT_RATE),
    ..Setting::new(
        spec::OSC2_RATE,
        text::MSG_OSC2_RATE,
        Control::Rate { speed: spec::OSC2_SPEED },
        Preset::Whole(74),
    )
};
pub static OSC2_RANGE: Setting = Setting {
    shown: Some(text::MSG_SHORT_RANGE),
    ..Setting::new(
        spec::OSC2_RANGE,
        text::MSG_OSC2_RANGE,
        Control::Steps { values: &FOOTAGES, format: StepFormat::Footage },
        Preset::Whole(16),
    )
};
pub static OSC2_WAVE: Setting = Setting {
    shown: Some(text::MSG_SHORT_WAVE),
    ..Setting::new(
        spec::OSC2_WAVE,
        text::MSG_OSC2_WAVE,
        Control::choice(
            &[spec::TRIANGLE, spec::SHARK, spec::SAW, spec::SQUARE, spec::WIDE, spec::NARROW],
            &text::MSG_ASHEVILLE_OSC2_WAVE_NAMES,
        ),
        Preset::Text(spec::SAW),
    )
};
pub static OSC2_SHAPE: Setting = Setting {
    shown: Some(text::MSG_SHORT_SHAPE),
    ..Setting::percent(spec::OSC2_SHAPE, text::MSG_OSC2_SHAPE, 33)
};
pub static OSC2_TUNE: Setting = Setting {
    shown: Some(text::MSG_SHORT_TUNE),
    ..Setting::new(
        spec::OSC2_TUNE,
        text::MSG_OSC2_TUNE,
        Control::bounded(-2400, 2400, text::MSG_ASHEVILLE_OSC2_TUNE_UNIT),
        Preset::Whole(8),
    )
};
pub static OSC2_FINE: Setting = Setting {
    shown: Some(text::MSG_SHORT_FINE),
    ..Setting::new(
        spec::OSC2_FINE,
        text::MSG_OSC2_FINE,
        Control::gauge(-100, 100, Unit::TenthCents),
        Preset::Whole(0),
    )
};
pub static OSC2_MIX: Setting = Setting {
    shown: Some(text::MSG_SHORT_MIX),
    ..Setting::percent(spec::OSC2_MIX, text::MSG_OSC2_MIX, 60)
};
pub static OSC2_SUB: Setting = Setting {
    shown: Some(text::MSG_SHORT_SUB),
    ..Setting::new(
        spec::OSC2_SUB,
        text::MSG_OSC2_SUB,
        Control::Steps { values: &SUB_OCTAVES, format: StepFormat::SubOctaves },
        Preset::Whole(NO_SUB),
    )
};
pub static OSC2_ON: Setting =
    Setting { shown: Some(text::MSG_SHORT_ON), ..Setting::on(spec::OSC2_ON, text::MSG_OSC2_ON) };
pub static OSC3_SPEED: Setting = Setting {
    shown: Some(text::MSG_SHORT_SPEED),
    ..Setting::new(
        spec::OSC3_SPEED,
        text::MSG_OSC3_SPEED,
        Control::choice(AshevilleSpeed::WORDS, &text::MSG_ASHEVILLE_OSC3_SPEED_NAMES),
        Preset::Text(part_values::AUDIO),
    )
};
pub static OSC3_RATE: Setting = Setting {
    shown: Some(text::MSG_SHORT_RATE),
    ..Setting::new(
        spec::OSC3_RATE,
        text::MSG_OSC3_RATE,
        Control::Rate { speed: spec::OSC3_SPEED },
        Preset::Whole(74),
    )
};
pub static OSC3_RANGE: Setting = Setting {
    shown: Some(text::MSG_SHORT_RANGE),
    ..Setting::new(
        spec::OSC3_RANGE,
        text::MSG_OSC3_RANGE,
        Control::Steps { values: &LOW_RANGE_FOOTAGES, format: StepFormat::Footage },
        Preset::Whole(32),
    )
};
pub static OSC3_WAVE: Setting = Setting {
    shown: Some(text::MSG_SHORT_WAVE),
    ..Setting::new(
        spec::OSC3_WAVE,
        text::MSG_OSC3_WAVE,
        Control::choice(
            &[spec::TRIANGLE, spec::REVERSE_SAW, spec::SAW, spec::SQUARE, spec::WIDE, spec::NARROW],
            &text::MSG_ASHEVILLE_OSC3_WAVE_NAMES,
        ),
        Preset::Text(spec::SQUARE),
    )
};
pub static OSC3_SHAPE: Setting = Setting {
    shown: Some(text::MSG_SHORT_SHAPE),
    ..Setting::percent(spec::OSC3_SHAPE, text::MSG_OSC3_SHAPE, 33)
};
pub static OSC3_TUNE: Setting = Setting {
    shown: Some(text::MSG_SHORT_TUNE),
    ..Setting::new(
        spec::OSC3_TUNE,
        text::MSG_OSC3_TUNE,
        Control::bounded(-2400, 2400, text::MSG_ASHEVILLE_OSC3_TUNE_UNIT),
        Preset::Whole(-5),
    )
};
pub static OSC3_FINE: Setting = Setting {
    shown: Some(text::MSG_SHORT_FINE),
    ..Setting::new(
        spec::OSC3_FINE,
        text::MSG_OSC3_FINE,
        Control::gauge(-100, 100, Unit::TenthCents),
        Preset::Whole(0),
    )
};
pub static OSC3_MIX: Setting = Setting {
    shown: Some(text::MSG_SHORT_MIX),
    ..Setting::percent(spec::OSC3_MIX, text::MSG_OSC3_MIX, 50)
};
pub static OSC3_SUB: Setting = Setting {
    shown: Some(text::MSG_SHORT_SUB),
    ..Setting::new(
        spec::OSC3_SUB,
        text::MSG_OSC3_SUB,
        Control::Steps { values: &SUB_OCTAVES, format: StepFormat::SubOctaves },
        Preset::Whole(NO_SUB),
    )
};
pub static OSC3_ON: Setting =
    Setting { shown: Some(text::MSG_SHORT_ON), ..Setting::on(spec::OSC3_ON, text::MSG_OSC3_ON) };
pub static NOISE_LEVEL: Setting = Setting::percent(spec::NOISE_LEVEL, text::MSG_NOISE_LEVEL, 0);
pub static RING: Setting = Setting::percent(spec::RING, text::MSG_RING, 0);
pub static TUNE_SNAP: Setting = Setting::off(spec::TUNE_SNAP, text::MSG_TUNE_SNAP);
pub static DRIFT: Setting = Setting::percent(spec::DRIFT, text::MSG_DRIFT, 30);
pub static FEEDBACK_ON: Setting = Setting::off(spec::FEEDBACK_ON, text::MSG_FEEDBACK_ON);
pub static FEEDBACK: Setting = Setting::percent(spec::FEEDBACK, text::MSG_FEEDBACK, 0);

pub static ASHEVILLE: Part = Part {
    name: spec::ASHEVILLE,
    shown_name: text::MSG_ASHEVILLE_NAME,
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
    layout: Layout::Object,
    starts_on: &[],
    // Each of the three oscillators, to read and to move, in place of one oscillator's.
    offers: MatrixOffers {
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
