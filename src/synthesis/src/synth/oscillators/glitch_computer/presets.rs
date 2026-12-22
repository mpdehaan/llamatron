// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The presets of Glitch Computer, its plain sound first.

use super::text;
use crate::constants::spec;
use crate::synth::presets::{SoundPreset, CLEAN_AMP, NO_FILTER, NO_PART};
use crate::PartConfig::{List, Map, Text, Whole};

pub(crate) static PRESETS: &[SoundPreset] = &[
    SoundPreset::new(
        text::MSG_ENGINE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(87)),
            (spec::VOICES, Whole(1)),
            (spec::OSCILLATORS, Map(&[(spec::TYPE, Text(spec::GLITCH_COMPUTER))])),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_SQUARE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(85)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::GLITCH_COMPUTER)), (spec::TONE, Text(spec::TONE_A))]),
            ),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_BROKEN_PRESET,
        Map(&[
            (spec::VOLUME, Whole(88)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::GLITCH_COMPUTER)), (spec::TONE, Text(spec::TONE_C))]),
            ),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_GARGLE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(117)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::GLITCH_COMPUTER)), (spec::TONE, Text(spec::TONE_E))]),
            ),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_DATA_PRESET,
        Map(&[
            (spec::VOLUME, Whole(108)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::GLITCH_COMPUTER)), (spec::TONE, Text(spec::TONE_G))]),
            ),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_STATIC_PRESET,
        Map(&[
            (spec::VOLUME, Whole(149)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::GLITCH_COMPUTER)), (spec::TONE, Text(spec::TONE_H))]),
            ),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_NOISE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(150)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::GLITCH_COMPUTER)), (spec::TONE, Text(spec::TONE_J))]),
            ),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
];
