// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The presets of Pocket, its plain sound first.

use super::text;
use crate::constants::file_format::DutyWords;
use crate::constants::spec;
use crate::synth::presets::{SoundPreset, CLEAN_AMP, NO_FILTER, NO_PART};
use crate::PartConfig::{List, Map, Text, Whole};

pub(crate) static PRESETS: &[SoundPreset] = &[
    SoundPreset::new(
        text::MSG_PULSE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(57)),
            (spec::VOICES, Whole(1)),
            (spec::OSCILLATORS, Map(&[(spec::TYPE, Text(spec::POCKET))])),
            (
                spec::ENVELOPES,
                List(&[Map(&[(spec::TYPE, Text(spec::CHIP_STEPS))]), NO_PART, NO_PART]),
            ),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_SQUARE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(36)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::POCKET)), (spec::DUTY, Text(spec::HALF))]),
            ),
            (
                spec::ENVELOPES,
                List(&[Map(&[(spec::TYPE, Text(spec::CHIP_STEPS))]), NO_PART, NO_PART]),
            ),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_THIN_PULSE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(77)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::POCKET)), (spec::DUTY, Text(DutyWords::EIGHTH))]),
            ),
            (
                spec::ENVELOPES,
                List(&[Map(&[(spec::TYPE, Text(spec::CHIP_STEPS))]), NO_PART, NO_PART]),
            ),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_PULSE_PLUCK_PRESET,
        Map(&[
            (spec::VOICES, Whole(1)),
            (spec::OSCILLATORS, Map(&[(spec::TYPE, Text(spec::POCKET))])),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[(spec::TYPE, Text(spec::CHIP_STEPS)), (spec::LEVEL_PACE, Whole(2))]),
                    NO_PART,
                    NO_PART,
                ]),
            ),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_TRIANGLE_BASS_PRESET,
        Map(&[
            (spec::VOLUME, Whole(77)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::POCKET)), (spec::CHIP_VOICE, Text(spec::WAVE))]),
            ),
            (
                spec::ENVELOPES,
                List(&[Map(&[(spec::TYPE, Text(spec::CHIP_STEPS))]), NO_PART, NO_PART]),
            ),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_SINE_LEAD_PRESET,
        Map(&[
            (spec::VOLUME, Whole(44)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::POCKET)),
                    (spec::CHIP_VOICE, Text(spec::WAVE)),
                    (spec::WAVE_SHAPE, Text(spec::SINE)),
                ]),
            ),
            (
                spec::ENVELOPES,
                List(&[Map(&[(spec::TYPE, Text(spec::CHIP_STEPS))]), NO_PART, NO_PART]),
            ),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_NOISE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(40)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::POCKET)), (spec::CHIP_VOICE, Text(spec::NOISE))]),
            ),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[(spec::TYPE, Text(spec::CHIP_STEPS)), (spec::LEVEL_PACE, Whole(1))]),
                    NO_PART,
                    NO_PART,
                ]),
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
                Map(&[(spec::TYPE, Text(spec::POCKET)), (spec::SWEEP_PACE, Whole(3))]),
            ),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[(spec::TYPE, Text(spec::CHIP_STEPS)), (spec::LEVEL_PACE, Whole(2))]),
                    NO_PART,
                    NO_PART,
                ]),
            ),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
];
