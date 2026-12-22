// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The presets of Speech, its plain sound first.

use super::text;
use crate::constants::spec;
use crate::synth::presets::{SoundPreset, CLEAN_AMP, NO_FILTER, NO_PART};
use crate::PartConfig::{List, Map, Text, Whole};

pub(crate) static PRESETS: &[SoundPreset] = &[
    SoundPreset::new(
        text::MSG_COMPUTER_VOICE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(150)),
            (spec::VOICES, Whole(1)),
            (spec::OSCILLATORS, Map(&[(spec::TYPE, Text(spec::SPEECH))])),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_TOY_VOICE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(85)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::SPEECH)), (spec::MODE, Text(spec::TOY))]),
            ),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_ROBOT_VOICE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(150)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::SPEECH)), (spec::SPEECH_VOICE, Text(spec::ROBOT_1))]),
            ),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_SPOKEN_VOICE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(150)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::SPEECH)), (spec::SPEECH_PITCH, Text(spec::SPOKEN))]),
            ),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_LOW_VOICE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(134)),
            (spec::VOICES, Whole(1)),
            (spec::OSCILLATORS, Map(&[(spec::TYPE, Text(spec::SPEECH)), (spec::SIZE, Whole(-7))])),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
];
