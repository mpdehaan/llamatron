// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The presets of Glitch1, its plain sound first.

use super::text;
use crate::constants::spec;
use crate::synth::presets::{SoundPreset, CLEAN_AMP, NO_ENVELOPES, NO_FILTER};
use crate::PartConfig::{Map, Text, Whole};

pub(crate) static PRESETS: &[SoundPreset] = &[
    SoundPreset::new(
        text::MSG_KICK_PRESET,
        Map(&[
            (spec::OSCILLATORS, Map(&[(spec::TYPE, Text(spec::GLITCH_DRUM))])),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_TOM_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::GLITCH_DRUM)),
                    (spec::MODE, Text(spec::NORMAL)),
                    (spec::SPREAD, Whole(50)),
                    (spec::HARMONICS, Whole(40)),
                    (spec::DECAY, Whole(500)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_METAL_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::GLITCH_DRUM)),
                    (spec::MODE, Text(spec::METAL)),
                    (spec::SPREAD, Whole(100)),
                    (spec::HARMONICS, Whole(60)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_FLAM_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::GLITCH_DRUM)),
                    (spec::MODE, Text(spec::ROLL)),
                    (spec::SPREAD, Whole(40)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_ROLL_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::GLITCH_DRUM)),
                    (spec::MODE, Text(spec::ROLL)),
                    (spec::HARMONICS, Whole(100)),
                    (spec::SPREAD, Whole(80)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_ZAP_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::GLITCH_DRUM)),
                    (spec::MODE, Text(spec::ROLL)),
                    (spec::HARMONICS, Whole(100)),
                    (spec::SPREAD, Whole(0)),
                    (spec::DECAY, Whole(250)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_NOISE_HIT_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::GLITCH_DRUM)),
                    (spec::MODE, Text(spec::NORMAL)),
                    (spec::ATTACK, Whole(20)),
                    (spec::HARMONICS, Whole(80)),
                    (spec::DECAY, Whole(200)),
                    (spec::BODY, Whole(10)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
];
