// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The presets of Basic, its plain sound first.

use super::text;
use crate::constants::file_format::{LfoWords, SoundWords};
use crate::constants::spec;
use crate::synth::presets::{SoundPreset, CLEAN_AMP, NO_FILTER, NO_PART};
use crate::PartConfig::{Flag, List, Map, Text, Whole};

pub(crate) static PRESETS: &[SoundPreset] = &[
    SoundPreset::new(
        text::MSG_SAW_PRESET,
        Map(&[
            (spec::VOLUME, Whole(92)),
            (spec::VOICES, Whole(4)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::BASIC)),
                    (spec::OSCILLATORS, List(&[Map(&[(spec::WAVEFORM, Text(spec::SAW))])])),
                ]),
            ),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_SQUARE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(55)),
            (spec::VOICES, Whole(4)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::BASIC)),
                    (spec::OSCILLATORS, List(&[Map(&[(spec::WAVEFORM, Text(spec::SQUARE))])])),
                ]),
            ),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_TRIANGLE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(99)),
            (spec::VOICES, Whole(4)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::BASIC)),
                    (spec::OSCILLATORS, List(&[Map(&[(spec::WAVEFORM, Text(spec::TRIANGLE))])])),
                ]),
            ),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_SINE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(81)),
            (spec::VOICES, Whole(4)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::BASIC)),
                    (spec::OSCILLATORS, List(&[Map(&[(spec::WAVEFORM, Text(spec::SINE))])])),
                ]),
            ),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_PULSE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(57)),
            (spec::VOICES, Whole(4)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::BASIC)),
                    (spec::OSCILLATORS, List(&[Map(&[(spec::WAVEFORM, Text(spec::PULSE))])])),
                ]),
            ),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
            (
                spec::LFOS,
                List(&[Map(&[
                    (LfoWords::ON, Flag(true)),
                    (spec::SHAPE, Text(spec::TRIANGLE)),
                    (spec::SPEED, Text(spec::LOW)),
                    (spec::RATE_PERCENT, Whole(80)),
                ])]),
            ),
            (
                spec::MATRIX,
                List(&[Map(&[
                    (spec::SOURCE, Text(spec::LFO1)),
                    (spec::VIA, Text(spec::NONE)),
                    (spec::DESTINATION, Text(spec::PULSE_WIDTH)),
                    (spec::AMOUNT, Whole(70)),
                ])]),
            ),
        ]),
    ),
    SoundPreset::new(
        text::MSG_SAW_BASS_PRESET,
        Map(&[
            (spec::VOLUME, Whole(149)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::BASIC)),
                    (spec::OSCILLATORS, List(&[Map(&[(spec::WAVEFORM, Text(spec::SAW))])])),
                ]),
            ),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(1)),
                        (spec::DECAY, Whole(200)),
                        (spec::SUSTAIN, Whole(80)),
                        (spec::RELEASE, Whole(60)),
                    ]),
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(0)),
                        (spec::DECAY, Whole(250)),
                        (spec::SUSTAIN, Whole(20)),
                    ]),
                    NO_PART,
                ]),
            ),
            (
                SoundWords::FILTER,
                Map(&[(spec::TYPE, Text(spec::LADDER)), (spec::CUTOFF, Whole(400))]),
            ),
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_SAW_PAD_PRESET,
        Map(&[
            (spec::VOLUME, Whole(65)),
            (spec::VOICES, Whole(6)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::BASIC)),
                    (spec::OSCILLATORS, List(&[Map(&[(spec::WAVEFORM, Text(spec::SAW))])])),
                ]),
            ),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(400)),
                        (spec::DECAY, Whole(400)),
                        (spec::SUSTAIN, Whole(80)),
                        (spec::RELEASE, Whole(800)),
                    ]),
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(600)),
                        (spec::DECAY, Whole(1000)),
                        (spec::SUSTAIN, Whole(50)),
                        (spec::RELEASE, Whole(800)),
                    ]),
                    NO_PART,
                ]),
            ),
            (
                SoundWords::FILTER,
                Map(&[
                    (spec::TYPE, Text(spec::LADDER)),
                    (spec::CUTOFF, Whole(900)),
                    (spec::ENV_AMOUNT, Whole(30)),
                ]),
            ),
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_SQUARE_LEAD_PRESET,
        Map(&[
            (spec::VOLUME, Whole(72)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::BASIC)),
                    (spec::OSCILLATORS, List(&[Map(&[(spec::WAVEFORM, Text(spec::SQUARE))])])),
                ]),
            ),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(1)),
                        (spec::DECAY, Whole(160)),
                        (spec::SUSTAIN, Whole(60)),
                        (spec::RELEASE, Whole(50)),
                    ]),
                    NO_PART,
                    NO_PART,
                ]),
            ),
            NO_FILTER,
            CLEAN_AMP,
            (
                spec::LFOS,
                List(&[Map(&[
                    (LfoWords::ON, Flag(true)),
                    (spec::SHAPE, Text(spec::SINE)),
                    (spec::SPEED, Text(spec::MEDIUM)),
                    (spec::RATE_PERCENT, Whole(76)),
                    (spec::FADE_IN, Whole(300)),
                    (spec::RESTART, Text(spec::EACH_NOTE)),
                ])]),
            ),
            (
                spec::MATRIX,
                List(&[Map(&[
                    (spec::SOURCE, Text(spec::LFO1)),
                    (spec::VIA, Text(spec::NONE)),
                    (spec::DESTINATION, Text(spec::PITCH)),
                    (spec::AMOUNT, Whole(1)),
                ])]),
            ),
        ]),
    ),
];
