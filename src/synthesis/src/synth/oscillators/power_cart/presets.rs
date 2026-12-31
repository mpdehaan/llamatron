// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The presets of PowerCart, its plain sound first.

use super::text;
use crate::constants::spec;
use crate::synth::oscillators::chip::DUTIES;
use crate::synth::presets::{SoundPreset, CLEAN_AMP, NO_FILTER};
use crate::PartConfig::{Exact, List, Map, Text, Whole};

pub(crate) static PRESETS: &[SoundPreset] = &[
    SoundPreset::new(
        text::MSG_PULSE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(60)),
            (spec::VOICES, Whole(1)),
            (spec::OSCILLATORS, Map(&[(spec::TYPE, Text(spec::POWER_CART))])),
            (
                spec::ENVELOPES,
                List(&[Map(&[(spec::TYPE, Text(spec::CHIP_STEPS)), (spec::LENGTH, Whole(64))])]),
            ),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_SQUARE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(55)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::POWER_CART)), (spec::DUTY, Exact(DUTIES[2]))]),
            ),
            (
                spec::ENVELOPES,
                List(&[Map(&[(spec::TYPE, Text(spec::CHIP_STEPS)), (spec::LENGTH, Whole(64))])]),
            ),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_THIN_PULSE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(73)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::POWER_CART)), (spec::DUTY, Exact(DUTIES[0]))]),
            ),
            (
                spec::ENVELOPES,
                List(&[Map(&[(spec::TYPE, Text(spec::CHIP_STEPS)), (spec::LENGTH, Whole(64))])]),
            ),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_PULSE_PLUCK_PRESET,
        Map(&[
            (spec::VOICES, Whole(1)),
            (spec::OSCILLATORS, Map(&[(spec::TYPE, Text(spec::POWER_CART))])),
            (
                spec::ENVELOPES,
                List(&[Map(&[(spec::TYPE, Text(spec::CHIP_STEPS)), (spec::LENGTH, Whole(16))])]),
            ),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_TRIANGLE_BASS_PRESET,
        Map(&[
            (spec::VOLUME, Whole(100)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::POWER_CART)),
                    (spec::CHIP_VOICE, Text(spec::TRIANGLE)),
                ]),
            ),
            (
                spec::ENVELOPES,
                List(&[Map(&[(spec::TYPE, Text(spec::CHIP_STEPS)), (spec::LENGTH, Whole(64))])]),
            ),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_NOISE_PRESET,
        Map(&[
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::POWER_CART)), (spec::CHIP_VOICE, Text(spec::NOISE))]),
            ),
            (
                spec::ENVELOPES,
                List(&[Map(&[(spec::TYPE, Text(spec::CHIP_STEPS)), (spec::LENGTH, Whole(12))])]),
            ),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_SHORT_NOISE_PRESET,
        Map(&[
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::POWER_CART)),
                    (spec::CHIP_VOICE, Text(spec::NOISE)),
                    (spec::NOISE, Text(spec::SHORT)),
                ]),
            ),
            (
                spec::ENVELOPES,
                List(&[Map(&[(spec::TYPE, Text(spec::CHIP_STEPS)), (spec::LENGTH, Whole(12))])]),
            ),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_FALLING_PULSE_PRESET,
        Map(&[
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::POWER_CART)), (spec::SWEEP_PACE, Whole(3))]),
            ),
            (
                spec::ENVELOPES,
                List(&[Map(&[(spec::TYPE, Text(spec::CHIP_STEPS)), (spec::LENGTH, Whole(20))])]),
            ),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
];
