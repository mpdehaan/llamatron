// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The presets of Asheville, its plain sound first.

use super::text;
use crate::constants::file_format::{LfoWords, SoundWords};
use crate::constants::spec;
use crate::synth::presets::{SoundPreset, NO_PART};
use crate::PartConfig::{Flag, List, Map, Text, Whole};

pub(crate) static PRESETS: &[SoundPreset] = &[
    SoundPreset::new(
        text::MSG_SAW_BASS_PRESET,
        Map(&[
            (spec::VOLUME, Whole(102)),
            (spec::VOICES, Whole(1)),
            (spec::OSCILLATORS, Map(&[(spec::TYPE, Text(spec::ASHEVILLE))])),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(2)),
                        (spec::DECAY, Whole(600)),
                        (spec::SUSTAIN, Whole(80)),
                        (spec::RELEASE, Whole(200)),
                    ]),
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(2)),
                        (spec::DECAY, Whole(400)),
                        (spec::SUSTAIN, Whole(30)),
                        (spec::RELEASE, Whole(300)),
                    ]),
                    NO_PART,
                ]),
            ),
            (
                SoundWords::FILTER,
                Map(&[
                    (spec::TYPE, Text(spec::LADDER)),
                    (spec::CUTOFF, Whole(900)),
                    (spec::RESONANCE, Whole(30)),
                    (spec::ENV_AMOUNT, Whole(55)),
                    (spec::KEY_TRACK, Whole(33)),
                    (spec::DRIVE, Whole(10)),
                ]),
            ),
            (spec::AMP, Map(&[(spec::TYPE, Text(spec::TRANSISTOR))])),
        ]),
    ),
    SoundPreset::new(
        text::MSG_SUB_BASS_PRESET,
        Map(&[
            (spec::VOLUME, Whole(122)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::ASHEVILLE)),
                    (spec::OSC1_WAVE, Text(spec::TRIANGLE)),
                    (spec::OSC1_SUB, Whole(1)),
                    (spec::OSC1_SUB_LEVEL, Whole(90)),
                    (spec::OSC2_ON, Flag(false)),
                    (spec::OSC3_ON, Flag(false)),
                ]),
            ),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(2)),
                        (spec::DECAY, Whole(300)),
                        (spec::SUSTAIN, Whole(90)),
                        (spec::RELEASE, Whole(120)),
                    ]),
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(0)),
                        (spec::DECAY, Whole(250)),
                        (spec::SUSTAIN, Whole(20)),
                        (spec::RELEASE, Whole(150)),
                    ]),
                    NO_PART,
                ]),
            ),
            (
                SoundWords::FILTER,
                Map(&[
                    (spec::TYPE, Text(spec::LADDER)),
                    (spec::CUTOFF, Whole(500)),
                    (spec::RESONANCE, Whole(10)),
                    (spec::ENV_AMOUNT, Whole(30)),
                    (spec::KEY_TRACK, Whole(33)),
                ]),
            ),
            (spec::AMP, Map(&[(spec::TYPE, Text(spec::TRANSISTOR))])),
        ]),
    ),
    SoundPreset::new(
        text::MSG_SAW_LEAD_PRESET,
        Map(&[
            (spec::VOLUME, Whole(140)),
            (spec::VOICES, Whole(1)),
            (spec::GLIDES, Flag(true)),
            (spec::GLIDE, Whole(40)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::ASHEVILLE)),
                    (spec::OSC1_RANGE, Whole(8)),
                    (spec::OSC2_RANGE, Whole(8)),
                    (spec::OSC3_ON, Flag(false)),
                ]),
            ),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(2)),
                        (spec::DECAY, Whole(250)),
                        (spec::SUSTAIN, Whole(60)),
                        (spec::RELEASE, Whole(120)),
                    ]),
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(0)),
                        (spec::DECAY, Whole(300)),
                        (spec::SUSTAIN, Whole(20)),
                        (spec::RELEASE, Whole(150)),
                    ]),
                    NO_PART,
                ]),
            ),
            (
                SoundWords::FILTER,
                Map(&[
                    (spec::TYPE, Text(spec::LADDER)),
                    (spec::CUTOFF, Whole(2200)),
                    (spec::ENV_AMOUNT, Whole(35)),
                ]),
            ),
            (spec::AMP, Map(&[(spec::TYPE, Text(spec::TRANSISTOR))])),
        ]),
    ),
    SoundPreset::new(
        text::MSG_PULSE_LEAD_PRESET,
        Map(&[
            (spec::VOLUME, Whole(129)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::ASHEVILLE)),
                    (spec::OSC1_RANGE, Whole(8)),
                    (spec::OSC1_WAVE, Text(spec::NARROW)),
                    (spec::OSC2_ON, Flag(false)),
                    (spec::OSC3_ON, Flag(false)),
                ]),
            ),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(2)),
                        (spec::DECAY, Whole(250)),
                        (spec::SUSTAIN, Whole(60)),
                        (spec::RELEASE, Whole(120)),
                    ]),
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(0)),
                        (spec::DECAY, Whole(300)),
                        (spec::SUSTAIN, Whole(20)),
                        (spec::RELEASE, Whole(150)),
                    ]),
                    NO_PART,
                ]),
            ),
            (
                SoundWords::FILTER,
                Map(&[
                    (spec::TYPE, Text(spec::LADDER)),
                    (spec::CUTOFF, Whole(2200)),
                    (spec::ENV_AMOUNT, Whole(35)),
                ]),
            ),
            (spec::AMP, Map(&[(spec::TYPE, Text(spec::TRANSISTOR))])),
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
    SoundPreset::new(
        text::MSG_FIFTH_LEAD_PRESET,
        Map(&[
            (spec::VOLUME, Whole(114)),
            (spec::VOICES, Whole(1)),
            (spec::GLIDES, Flag(true)),
            (spec::GLIDE, Whole(40)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::ASHEVILLE)),
                    (spec::OSC1_RANGE, Whole(8)),
                    (spec::OSC2_RANGE, Whole(8)),
                    (spec::OSC2_TUNE, Whole(700)),
                    (spec::OSC3_RANGE, Whole(16)),
                    (spec::OSC3_WAVE, Text(spec::SAW)),
                    (spec::OSC3_TUNE, Whole(0)),
                    (spec::OSC3_MIX, Whole(40)),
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
                        (spec::DECAY, Whole(400)),
                        (spec::SUSTAIN, Whole(30)),
                        (spec::RELEASE, Whole(200)),
                    ]),
                    NO_PART,
                ]),
            ),
            (
                SoundWords::FILTER,
                Map(&[
                    (spec::TYPE, Text(spec::LADDER)),
                    (spec::CUTOFF, Whole(1800)),
                    (spec::ENV_AMOUNT, Whole(40)),
                ]),
            ),
            (spec::AMP, Map(&[(spec::TYPE, Text(spec::TRANSISTOR))])),
        ]),
    ),
    SoundPreset::new(
        text::MSG_PLUCK_PRESET,
        Map(&[
            (spec::VOLUME, Whole(140)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::ASHEVILLE)),
                    (spec::OSC1_RANGE, Whole(8)),
                    (spec::OSC2_RANGE, Whole(8)),
                    (spec::OSC3_ON, Flag(false)),
                ]),
            ),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(1)),
                        (spec::DECAY, Whole(350)),
                        (spec::SUSTAIN, Whole(0)),
                        (spec::RELEASE, Whole(250)),
                    ]),
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(0)),
                        (spec::DECAY, Whole(180)),
                        (spec::SUSTAIN, Whole(0)),
                        (spec::RELEASE, Whole(180)),
                    ]),
                    NO_PART,
                ]),
            ),
            (
                SoundWords::FILTER,
                Map(&[
                    (spec::TYPE, Text(spec::LADDER)),
                    (spec::CUTOFF, Whole(500)),
                    (spec::RESONANCE, Whole(30)),
                    (spec::ENV_AMOUNT, Whole(70)),
                ]),
            ),
            (spec::AMP, Map(&[(spec::TYPE, Text(spec::TRANSISTOR))])),
        ]),
    ),
];
