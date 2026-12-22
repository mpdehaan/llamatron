// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The presets of Drone, its plain sound first.

use super::{constants, text};
use crate::constants::spec;
use crate::synth::presets::{SoundPreset, CLEAN_AMP, NO_FILTER, NO_PART};
use crate::PartConfig::{List, Map, Text, Whole};

pub(crate) static PRESETS: &[SoundPreset] = &[
    SoundPreset::new(
        text::MSG_DRONE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(78)),
            (spec::VOICES, Whole(1)),
            (spec::OSCILLATORS, Map(&[(spec::TYPE, Text(constants::NAME))])),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_CLEAN_DRONE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(122)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(constants::NAME)),
                    (constants::BAND, Text(constants::CLEAN)),
                    (constants::DIRT, Whole(15)),
                    (constants::RASP, Whole(0)),
                    (constants::SHAPE1, Whole(0)),
                    (constants::HOWL, Whole(0)),
                ]),
            ),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_ROUGH_DRONE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(84)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(constants::NAME)),
                    (constants::DIRT_TYPE, Text(constants::RASPY)),
                    (constants::DIRT, Whole(100)),
                    (constants::RASP, Whole(100)),
                    (constants::TANGLE, Whole(70)),
                    (constants::BITE, Whole(80)),
                    (constants::FREQ, Whole(900)),
                    (constants::RESO, Whole(70)),
                    (constants::HOWL, Whole(50)),
                    (constants::SHAPE1, Whole(33)),
                    (constants::SHAPE2, Whole(100)),
                    (constants::SUB, Whole(20)),
                ]),
            ),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_LOW_DRONE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(100)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(constants::NAME)),
                    (constants::SUB_OCTAVE, Text(constants::TWO_OCTAVES_DOWN)),
                    (constants::SUB, Whole(80)),
                    (constants::FREQ, Whole(140)),
                    (constants::SWEEP, Whole(-20)),
                    (constants::INTERVAL, Whole(12)),
                    (constants::DETUNE, Whole(4)),
                ]),
            ),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_PULSING_DRONE_PRESET,
        Map(&[
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(constants::NAME)),
                    (constants::SPEED, Whole(20)),
                    (constants::PULSES, Whole(8)),
                    (constants::PULSE_AMOUNT, Whole(100)),
                    (constants::SWELL, Whole(30)),
                    (constants::BITE, Whole(100)),
                    (constants::ACCENT, Text(constants::FOURTH)),
                    (constants::SWEEP, Whole(0)),
                    (constants::FREQ, Whole(250)),
                    (constants::RESO, Whole(80)),
                    (constants::SUB, Whole(20)),
                    (constants::ENV_AMOUNT, Whole(0)),
                    (constants::SHAPE2, Whole(33)),
                ]),
            ),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_TALKING_DRONE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(150)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(constants::NAME)),
                    (constants::BAND, Text(constants::CLEAN)),
                    (constants::SPACING, Whole(50)),
                    (constants::TALK, Whole(100)),
                    (constants::PULSES, Whole(3)),
                    (constants::SWELL, Whole(60)),
                    (constants::RESO, Whole(85)),
                    (constants::SPEED, Whole(30)),
                    (constants::FREQ, Whole(450)),
                    (constants::SUB, Whole(20)),
                    (constants::SHAPE1, Whole(33)),
                    (constants::SHAPE2, Whole(33)),
                    (constants::ENV_AMOUNT, Whole(15)),
                    (constants::SWEEP, Whole(0)),
                ]),
            ),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_SLOW_DRONE_PRESET,
        Map(&[
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(constants::NAME)),
                    (constants::SPEED, Whole(300)),
                    (constants::SWEEP, Whole(-80)),
                    (constants::SWEEP_SHAPE, Whole(100)),
                    (constants::EVOLVE, Whole(100)),
                    (constants::PULSE_AMOUNT, Whole(0)),
                    (constants::ENV_TIME, Whole(200)),
                    (constants::ENV_AMOUNT, Whole(70)),
                    (constants::DRIFT, Whole(100)),
                    (constants::RESO, Whole(70)),
                ]),
            ),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_CHORD_DRONE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(105)),
            (spec::VOICES, Whole(1)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(constants::NAME)),
                    (constants::VOICES, Whole(6)),
                    (constants::TUNING, Text(constants::JUST)),
                    (constants::SPREAD, Whole(30)),
                    (constants::INTERVAL, Whole(12)),
                    (constants::DETUNE, Whole(0)),
                    (constants::DIRT, Whole(35)),
                ]),
            ),
            (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ADSR))]), NO_PART, NO_PART])),
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
];
