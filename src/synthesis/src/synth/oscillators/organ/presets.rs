// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The presets of Organ, its plain sound first.

use super::{constants, text};
use crate::constants::spec;
use crate::effects::rotary;
use crate::synth::presets::{SoundPreset, CLEAN_AMP, NO_ENVELOPES, NO_FILTER};
use crate::PartConfig::{List, Map, Text, Whole};

pub(crate) static PRESETS: &[SoundPreset] = &[
    SoundPreset::new(
        text::MSG_ROTARY_ORGAN_SLOW_PRESET,
        Map(&[
            (spec::VOLUME, Whole(80)),
            (spec::VOICES, Whole(8)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::ORGAN)),
                    (constants::DRAWBARS[0], Whole(8)),
                    (constants::DRAWBARS[1], Whole(8)),
                    (constants::DRAWBARS[2], Whole(8)),
                    (constants::DRAWBARS[3], Whole(0)),
                    (constants::DRAWBARS[4], Whole(0)),
                    (constants::DRAWBARS[5], Whole(0)),
                    (constants::DRAWBARS[6], Whole(0)),
                    (constants::DRAWBARS[7], Whole(0)),
                    (constants::DRAWBARS[8], Whole(0)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
            (spec::EFFECTS, List(&[Map(&[(spec::EFFECT, Text(spec::ROTARY))])])),
        ]),
    ),
    SoundPreset::new(
        text::MSG_ROTARY_ORGAN_FAST_PRESET,
        Map(&[
            (spec::VOLUME, Whole(83)),
            (spec::VOICES, Whole(8)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::ORGAN)),
                    (constants::DRAWBARS[0], Whole(8)),
                    (constants::DRAWBARS[1], Whole(8)),
                    (constants::DRAWBARS[2], Whole(8)),
                    (constants::DRAWBARS[3], Whole(0)),
                    (constants::DRAWBARS[4], Whole(0)),
                    (constants::DRAWBARS[5], Whole(0)),
                    (constants::DRAWBARS[6], Whole(0)),
                    (constants::DRAWBARS[7], Whole(0)),
                    (constants::DRAWBARS[8], Whole(0)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
            (
                spec::EFFECTS,
                List(&[Map(&[
                    (spec::EFFECT, Text(spec::ROTARY)),
                    (rotary::constants::SPEED, Whole(2)),
                ])]),
            ),
        ]),
    ),
    SoundPreset::new(
        text::MSG_ORGAN_PRESET,
        Map(&[
            (spec::VOLUME, Whole(87)),
            (spec::VOICES, Whole(8)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::ORGAN)),
                    (constants::DRAWBARS[0], Whole(8)),
                    (constants::DRAWBARS[1], Whole(8)),
                    (constants::DRAWBARS[2], Whole(8)),
                    (constants::DRAWBARS[3], Whole(0)),
                    (constants::DRAWBARS[4], Whole(0)),
                    (constants::DRAWBARS[5], Whole(0)),
                    (constants::DRAWBARS[6], Whole(0)),
                    (constants::DRAWBARS[7], Whole(0)),
                    (constants::DRAWBARS[8], Whole(0)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_FULL_ORGAN_PRESET,
        Map(&[
            (spec::VOLUME, Whole(39)),
            (spec::VOICES, Whole(8)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::ORGAN)),
                    (constants::DRAWBARS[0], Whole(8)),
                    (constants::DRAWBARS[1], Whole(8)),
                    (constants::DRAWBARS[2], Whole(8)),
                    (constants::DRAWBARS[3], Whole(8)),
                    (constants::DRAWBARS[4], Whole(8)),
                    (constants::DRAWBARS[5], Whole(8)),
                    (constants::DRAWBARS[6], Whole(8)),
                    (constants::DRAWBARS[7], Whole(8)),
                    (constants::DRAWBARS[8], Whole(8)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_PERCUSSION_ORGAN_PRESET,
        Map(&[
            (spec::VOLUME, Whole(89)),
            (spec::VOICES, Whole(8)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::ORGAN)),
                    (constants::DRAWBARS[0], Whole(8)),
                    (constants::DRAWBARS[1], Whole(8)),
                    (constants::DRAWBARS[2], Whole(8)),
                    (constants::DRAWBARS[3], Whole(0)),
                    (constants::DRAWBARS[4], Whole(0)),
                    (constants::DRAWBARS[5], Whole(0)),
                    (constants::DRAWBARS[6], Whole(0)),
                    (constants::DRAWBARS[7], Whole(0)),
                    (constants::DRAWBARS[8], Whole(0)),
                    (constants::PERCUSSION, Text(constants::ON)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_FLUTE_ORGAN_PRESET,
        Map(&[
            (spec::VOLUME, Whole(112)),
            (spec::VOICES, Whole(8)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::ORGAN)),
                    (constants::DRAWBARS[0], Whole(0)),
                    (constants::DRAWBARS[1], Whole(0)),
                    (constants::DRAWBARS[2], Whole(8)),
                    (constants::DRAWBARS[3], Whole(8)),
                    (constants::DRAWBARS[4], Whole(0)),
                    (constants::DRAWBARS[5], Whole(0)),
                    (constants::DRAWBARS[6], Whole(0)),
                    (constants::DRAWBARS[7], Whole(0)),
                    (constants::DRAWBARS[8], Whole(0)),
                    (constants::KEY_CLICK, Whole(10)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
];
