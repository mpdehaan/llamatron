// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The presets of Growl, its plain sound first.

use super::{constants, text};
use crate::constants::file_format::SoundWords;
use crate::constants::spec;
use crate::synth::presets::{SoundPreset, CLEAN_AMP};
use crate::PartConfig::{Flag, List, Map, Text, Whole};

pub(crate) static PRESETS: &[SoundPreset] = &[
    SoundPreset::new(
        text::MSG_GROWL_BASS_PRESET,
        Map(&[
            (spec::VOLUME, Whole(100)),
            (spec::VOICES, Whole(1)),
            (spec::OSCILLATORS, Map(&[(spec::TYPE, Text(constants::NAME))])),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(2)),
                        (spec::DECAY, Whole(300)),
                        (spec::SUSTAIN, Whole(80)),
                        (spec::RELEASE, Whole(120)),
                    ]),
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(0)),
                        (spec::DECAY, Whole(250)),
                        (spec::SUSTAIN, Whole(20)),
                    ]),
                ]),
            ),
            (
                SoundWords::FILTER,
                Map(&[
                    (spec::TYPE, Text(constants::NAME)),
                    (spec::CUTOFF, Whole(375)),
                    (spec::ENV_AMOUNT, Whole(45)),
                    (spec::KEY_TRACK, Whole(38)),
                ]),
            ),
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_GROWL_LEAD_PRESET,
        Map(&[
            (spec::VOLUME, Whole(100)),
            (spec::VOICES, Whole(1)),
            (spec::GLIDES, Flag(true)),
            (spec::GLIDE, Whole(50)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(constants::NAME)),
                    (constants::OSC1_OCTAVE, Whole(4)),
                    (constants::OSC2_OCTAVE, Whole(4)),
                ]),
            ),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(2)),
                        (spec::DECAY, Whole(250)),
                        (spec::SUSTAIN, Whole(70)),
                        (spec::RELEASE, Whole(150)),
                    ]),
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(0)),
                        (spec::DECAY, Whole(250)),
                        (spec::SUSTAIN, Whole(20)),
                    ]),
                ]),
            ),
            (
                SoundWords::FILTER,
                Map(&[
                    (spec::TYPE, Text(constants::NAME)),
                    (spec::CUTOFF, Whole(1125)),
                    (spec::ENV_AMOUNT, Whole(38)),
                    (spec::KEY_TRACK, Whole(38)),
                ]),
            ),
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_BAND_GROWL_PRESET,
        Map(&[
            (spec::VOLUME, Whole(31)),
            (spec::VOICES, Whole(1)),
            (spec::OSCILLATORS, Map(&[(spec::TYPE, Text(constants::NAME))])),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(2)),
                        (spec::DECAY, Whole(300)),
                        (spec::SUSTAIN, Whole(80)),
                        (spec::RELEASE, Whole(120)),
                    ]),
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(0)),
                        (spec::DECAY, Whole(250)),
                        (spec::SUSTAIN, Whole(20)),
                    ]),
                ]),
            ),
            (
                SoundWords::FILTER,
                Map(&[
                    (spec::TYPE, Text(constants::NAME)),
                    (spec::CUTOFF, Whole(750)),
                    (spec::MODE, Text(spec::BAND)),
                    (spec::ENV_AMOUNT, Whole(45)),
                    (spec::KEY_TRACK, Whole(38)),
                    (spec::DRIVE, Whole(20)),
                ]),
            ),
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_FM_GROWL_PRESET,
        Map(&[
            (spec::VOLUME, Whole(97)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(constants::NAME)), (constants::FM, Whole(50))]),
            ),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(2)),
                        (spec::DECAY, Whole(300)),
                        (spec::SUSTAIN, Whole(80)),
                        (spec::RELEASE, Whole(120)),
                    ]),
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(0)),
                        (spec::DECAY, Whole(250)),
                        (spec::SUSTAIN, Whole(20)),
                    ]),
                ]),
            ),
            (
                SoundWords::FILTER,
                Map(&[
                    (spec::TYPE, Text(constants::NAME)),
                    (spec::CUTOFF, Whole(625)),
                    (spec::ENV_AMOUNT, Whole(45)),
                    (spec::KEY_TRACK, Whole(38)),
                ]),
            ),
            CLEAN_AMP,
        ]),
    ),
];
