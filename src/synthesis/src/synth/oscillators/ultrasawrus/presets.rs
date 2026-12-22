// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The presets of Ultrasawrus, its plain sound first.

use super::text;
use crate::constants::spec;
use crate::synth::presets::{SoundPreset, CLEAN_AMP, NO_FILTER, NO_PART};
use crate::PartConfig::{List, Map, Text, Whole};

pub(crate) static PRESETS: &[SoundPreset] = &[
    SoundPreset::new(
        text::MSG_SAW_CHORDS_PRESET,
        Map(&[
            (spec::VOICES, Whole(8)),
            (spec::OSCILLATORS, Map(&[(spec::TYPE, Text(spec::ULTRASAWRUS))])),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_SAW_LEAD_PRESET,
        Map(&[
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::ULTRASAWRUS)),
                    (spec::SAWS, Text(spec::NINE)),
                    (spec::SPREAD, Whole(35)),
                    (spec::STEREO_WIDTH, Text(spec::HALF)),
                    (spec::OCTAVE_UP, Whole(20)),
                ]),
            ),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(2)),
                        (spec::DECAY, Whole(200)),
                        (spec::SUSTAIN, Whole(80)),
                        (spec::RELEASE, Whole(150)),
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
        text::MSG_SAW_PAD_PRESET,
        Map(&[
            (spec::VOLUME, Whole(95)),
            (spec::VOICES, Whole(8)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::ULTRASAWRUS)),
                    (spec::SAWS, Text(spec::SIXTEEN)),
                    (spec::CHORUS, Text(spec::LIGHT)),
                ]),
            ),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(300)),
                        (spec::DECAY, Whole(400)),
                        (spec::SUSTAIN, Whole(80)),
                        (spec::RELEASE, Whole(600)),
                    ]),
                    NO_PART,
                    NO_PART,
                ]),
            ),
            NO_FILTER,
            (
                spec::AMP,
                Map(&[
                    (spec::TYPE, Text(spec::OTA_VCA)),
                    (spec::RESPONSE, Whole(20)),
                    (spec::DRIVE, Whole(5)),
                ]),
            ),
        ]),
    ),
    SoundPreset::new(
        text::MSG_SAW_STAB_PRESET,
        Map(&[
            (spec::VOICES, Whole(8)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::ULTRASAWRUS)), (spec::SPREAD, Whole(60))]),
            ),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(2)),
                        (spec::DECAY, Whole(350)),
                        (spec::SUSTAIN, Whole(0)),
                        (spec::RELEASE, Whole(200)),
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
        text::MSG_SAW_BASS_PRESET,
        Map(&[
            (spec::VOLUME, Whole(101)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::ULTRASAWRUS)),
                    (spec::SAWS, Text(spec::SEVEN)),
                    (spec::SPREAD, Whole(25)),
                    (spec::STEREO_WIDTH, Text(spec::MONO)),
                    (spec::SUB, Whole(60)),
                    (spec::DRIVE, Whole(20)),
                ]),
            ),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(2)),
                        (spec::DECAY, Whole(300)),
                        (spec::SUSTAIN, Whole(80)),
                        (spec::RELEASE, Whole(100)),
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
        text::MSG_SAW_CHORDS_OCTAVES_PRESET,
        Map(&[
            (spec::VOLUME, Whole(89)),
            (spec::VOICES, Whole(8)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::ULTRASAWRUS)),
                    (spec::OCTAVE_UP, Whole(50)),
                    (spec::OCTAVE_DOWN, Whole(50)),
                ]),
            ),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
];
