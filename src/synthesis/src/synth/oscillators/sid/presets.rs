// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The presets of SID, its plain sound first.

use super::text;
use crate::constants::spec;
use crate::synth::presets::{SoundPreset, CLEAN_AMP, NO_FILTER, NO_PART};
use crate::PartConfig::{List, Map, Text, Whole, Wholes};

pub(crate) static PRESETS: &[SoundPreset] = &[
    SoundPreset::new(
        text::MSG_PULSE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(77)),
            (spec::VOICES, Whole(1)),
            (spec::OSCILLATORS, Map(&[(spec::TYPE, Text(spec::SID))])),
            (
                spec::ENVELOPES,
                List(&[Map(&[(spec::TYPE, Text(spec::SID_ADSR))]), NO_PART, NO_PART]),
            ),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_SAW_PRESET,
        Map(&[
            (spec::VOLUME, Whole(150)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::SID)), (spec::WAVE, Text(spec::SAW))]),
            ),
            (
                spec::ENVELOPES,
                List(&[Map(&[(spec::TYPE, Text(spec::SID_ADSR))]), NO_PART, NO_PART]),
            ),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_TRIANGLE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(144)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::SID)), (spec::WAVE, Text(spec::TRIANGLE))]),
            ),
            (
                spec::ENVELOPES,
                List(&[Map(&[(spec::TYPE, Text(spec::SID_ADSR))]), NO_PART, NO_PART]),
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
                Map(&[(spec::TYPE, Text(spec::SID)), (spec::WAVE, Text(spec::NOISE))]),
            ),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[
                        (spec::TYPE, Text(spec::SID_ADSR)),
                        (spec::DECAY, Whole(4)),
                        (spec::SUSTAIN, Whole(0)),
                        (spec::RELEASE, Whole(4)),
                    ]),
                    NO_PART,
                    NO_PART,
                ]),
            ),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_PULSE_ARPEGGIO_PRESET,
        Map(&[
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::SID)), (spec::ARPEGGIO, Wholes(&[0, 4, 7]))]),
            ),
            (
                spec::ENVELOPES,
                List(&[Map(&[(spec::TYPE, Text(spec::SID_ADSR))]), NO_PART, NO_PART]),
            ),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
];
