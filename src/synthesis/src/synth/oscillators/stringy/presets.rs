// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The presets of Stringy, its plain sound first.

use super::{constants, text};
use crate::constants::spec;
use crate::effects::chorus;
use crate::synth::presets::{SoundPreset, CLEAN_AMP, NO_ENVELOPES, NO_FILTER};
use crate::PartConfig::{List, Map, Text, Whole};

pub(crate) static PRESETS: &[SoundPreset] = &[
    SoundPreset::new(
        text::MSG_STRINGS_PRESET,
        Map(&[
            (spec::VOLUME, Whole(81)),
            (spec::VOICES, Whole(8)),
            (spec::OSCILLATORS, Map(&[(spec::TYPE, Text(constants::NAME))])),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
            (spec::EFFECTS, List(&[Map(&[(spec::EFFECT, Text(chorus::constants::NAME))])])),
        ]),
    ),
    SoundPreset::new(
        text::MSG_HIGH_STRINGS_PRESET,
        Map(&[
            (spec::VOLUME, Whole(55)),
            (spec::VOICES, Whole(8)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(constants::NAME)),
                    (constants::VIOLIN, Whole(100)),
                    (constants::VIOLA, Whole(0)),
                    (constants::CELLO, Whole(0)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
            (spec::EFFECTS, List(&[Map(&[(spec::EFFECT, Text(chorus::constants::NAME))])])),
        ]),
    ),
    SoundPreset::new(
        text::MSG_LOW_STRINGS_PRESET,
        Map(&[
            (spec::VOLUME, Whole(79)),
            (spec::VOICES, Whole(8)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(constants::NAME)),
                    (constants::VIOLIN, Whole(0)),
                    (constants::VIOLA, Whole(30)),
                    (constants::CELLO, Whole(100)),
                    (constants::BASS, Whole(80)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
            (spec::EFFECTS, List(&[Map(&[(spec::EFFECT, Text(chorus::constants::NAME))])])),
        ]),
    ),
    SoundPreset::new(
        text::MSG_BRASS_PRESET,
        Map(&[
            (spec::VOLUME, Whole(73)),
            (spec::VOICES, Whole(8)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(constants::NAME)),
                    (constants::VIOLIN, Whole(0)),
                    (constants::VIOLA, Whole(0)),
                    (constants::CELLO, Whole(0)),
                    (constants::HORN, Whole(80)),
                    (constants::TRUMPET, Whole(80)),
                    (constants::CRESCENDO, Whole(60)),
                    (constants::SUSTAIN, Whole(300)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
            (spec::EFFECTS, List(&[Map(&[(spec::EFFECT, Text(chorus::constants::NAME))])])),
        ]),
    ),
    SoundPreset::new(
        text::MSG_STRINGS_AND_BRASS_PRESET,
        Map(&[
            (spec::VOLUME, Whole(76)),
            (spec::VOICES, Whole(8)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(constants::NAME)),
                    (constants::HORN, Whole(50)),
                    (constants::TRUMPET, Whole(40)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
            (spec::EFFECTS, List(&[Map(&[(spec::EFFECT, Text(chorus::constants::NAME))])])),
        ]),
    ),
    SoundPreset::new(
        text::MSG_SLOW_STRINGS_PRESET,
        Map(&[
            (spec::VOLUME, Whole(97)),
            (spec::VOICES, Whole(8)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(constants::NAME)),
                    (constants::CRESCENDO, Whole(1200)),
                    (constants::SUSTAIN, Whole(2500)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
            (spec::EFFECTS, List(&[Map(&[(spec::EFFECT, Text(chorus::constants::NAME))])])),
        ]),
    ),
];
