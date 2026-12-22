// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The presets of MechaDrum as a kit, its plain sound first.

use llamatron_midi::drums::GmDrum;

use super::{knobs, level, machine, note, pan, text, CHOKED, STARTING_VOICES};
use crate::constants::spec;
use crate::synth::presets::{SoundPreset, CLEAN_AMP, NO_ENVELOPES, NO_FILTER};
use crate::PartConfig::{List, Map, Text, Whole};

pub(crate) static PRESETS: &[SoundPreset] = &[
    SoundPreset::new(
        text::MSG_KIT_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::KIT)), (spec::KIT_VOICES, List(&STARTING_VOICES))]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_HOUSE_KIT_PRESET,
        Map(&[
            (spec::VOLUME, Whole(100)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::KIT)),
                    (
                        spec::KIT_VOICES,
                        List(&[
                            Map(&[
                                machine(spec::KICK),
                                (spec::KICK_MODEL, Text(spec::HARD)),
                                note(GmDrum::KICK),
                                knobs(&[58, 76, 56, 70, 64]),
                                level(100),
                            ]),
                            Map(&[machine(spec::KICK), note(GmDrum::KICK_2), level(92)]),
                            Map(&[
                                machine(spec::SNARE),
                                note(GmDrum::SNARE),
                                knobs(&[76, 40, 80, 80, 64]),
                                level(62),
                            ]),
                            Map(&[machine(spec::KARPLUS), note(GmDrum::HIGH_CONGA), level(60)]),
                            Map(&[
                                machine(spec::TOM),
                                note(GmDrum::LOW_TOM),
                                knobs(&[48, 44, 90, 90, 40]),
                                pan(-20),
                                level(84),
                            ]),
                            Map(&[
                                machine(spec::TOM),
                                note(GmDrum::MID_TOM),
                                knobs(&[66, 44, 90, 90, 40]),
                                level(84),
                            ]),
                            Map(&[
                                machine(spec::TOM),
                                note(GmDrum::HIGH_TOM),
                                knobs(&[90, 44, 90, 90, 40]),
                                pan(20),
                                level(84),
                            ]),
                            Map(&[
                                machine(spec::HATS),
                                note(GmDrum::CLOSED_HAT),
                                knobs(&[90, 8, 80, 64, 64]),
                                CHOKED,
                                level(58),
                            ]),
                            Map(&[
                                machine(spec::HATS),
                                note(GmDrum::OPEN_HAT),
                                knobs(&[80, 104, 84, 64, 64]),
                                CHOKED,
                                level(56),
                            ]),
                            Map(&[machine(spec::RIM), note(GmDrum::RIM), level(56)]),
                            Map(&[
                                machine(spec::CLAP),
                                note(GmDrum::CLAP),
                                knobs(&[64, 72, 64, 80, 64]),
                                level(76),
                            ]),
                            Map(&[machine(spec::COWBELL), note(GmDrum::COWBELL), level(40)]),
                        ]),
                    ),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_TECHNO_KIT_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::KIT)),
                    (
                        spec::KIT_VOICES,
                        List(&[
                            Map(&[
                                machine(spec::KICK),
                                (spec::KICK_MODEL, Text(spec::MORPH)),
                                note(GmDrum::KICK),
                                knobs(&[58, 64, 90, 100, 64]),
                                level(100),
                            ]),
                            Map(&[
                                machine(spec::KICK),
                                (spec::KICK_MODEL, Text(spec::HARD)),
                                note(GmDrum::KICK_2),
                                knobs(&[64, 40, 100, 64, 64]),
                                level(92),
                            ]),
                            Map(&[
                                machine(spec::SNARE),
                                (spec::SNARE_MODEL, Text(spec::GATED)),
                                note(GmDrum::SNARE),
                                knobs(&[72, 36, 90, 90, 64]),
                                level(100),
                            ]),
                            Map(&[
                                machine(spec::KARPLUS),
                                note(GmDrum::HIGH_CONGA),
                                knobs(&[64, 64, 90, 110, 64]),
                                level(58),
                            ]),
                            Map(&[
                                machine(spec::TOM),
                                (spec::TOM_MODEL, Text(spec::TRIANGLE)),
                                note(GmDrum::LOW_TOM),
                                knobs(&[36, 56, 40, 64, 64]),
                                pan(-20),
                                level(58),
                            ]),
                            Map(&[
                                machine(spec::TOM),
                                (spec::TOM_MODEL, Text(spec::TRIANGLE)),
                                note(GmDrum::MID_TOM),
                                knobs(&[60, 56, 40, 64, 64]),
                                level(58),
                            ]),
                            Map(&[
                                machine(spec::TOM),
                                (spec::TOM_MODEL, Text(spec::TRIANGLE)),
                                note(GmDrum::HIGH_TOM),
                                knobs(&[84, 56, 40, 64, 64]),
                                pan(20),
                                level(58),
                            ]),
                            Map(&[
                                machine(spec::HATS),
                                note(GmDrum::CLOSED_HAT),
                                knobs(&[84, 8, 110, 64, 64]),
                                CHOKED,
                                level(56),
                            ]),
                            Map(&[
                                machine(spec::HATS),
                                note(GmDrum::OPEN_HAT),
                                knobs(&[80, 70, 110, 64, 64]),
                                CHOKED,
                                level(50),
                            ]),
                            Map(&[
                                machine(spec::RIM),
                                (spec::RIM_MODEL, Text(spec::CLIPPED)),
                                note(GmDrum::RIM),
                                knobs(&[64, 64, 64, 100, 64]),
                                level(56),
                            ]),
                            Map(&[
                                machine(spec::CLAP),
                                (spec::CLAP_MODEL, Text(spec::EVEN)),
                                note(GmDrum::CLAP),
                                knobs(&[64, 50, 64, 64, 64]),
                                level(80),
                            ]),
                            Map(&[
                                machine(spec::COWBELL),
                                note(GmDrum::COWBELL),
                                knobs(&[64, 64, 100, 40, 64]),
                                level(40),
                            ]),
                        ]),
                    ),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_ELECTRO_KIT_PRESET,
        Map(&[
            (spec::VOLUME, Whole(75)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::KIT)),
                    (
                        spec::KIT_VOICES,
                        List(&[
                            Map(&[
                                machine(spec::KICK),
                                note(GmDrum::KICK),
                                knobs(&[56, 104, 48, 64, 64]),
                                level(100),
                            ]),
                            Map(&[
                                machine(spec::KICK),
                                note(GmDrum::KICK_2),
                                knobs(&[64, 56, 80, 80, 64]),
                                level(90),
                            ]),
                            Map(&[
                                machine(spec::SNARE),
                                note(GmDrum::SNARE),
                                knobs(&[78, 44, 84, 56, 80]),
                                level(64),
                            ]),
                            Map(&[machine(spec::KARPLUS), note(GmDrum::HIGH_CONGA), level(60)]),
                            Map(&[
                                machine(spec::TOM),
                                note(GmDrum::LOW_TOM),
                                knobs(&[36, 84, 56, 40, 64]),
                                pan(-20),
                                level(86),
                            ]),
                            Map(&[
                                machine(spec::TOM),
                                note(GmDrum::MID_TOM),
                                knobs(&[60, 84, 56, 40, 64]),
                                level(86),
                            ]),
                            Map(&[
                                machine(spec::TOM),
                                note(GmDrum::HIGH_TOM),
                                knobs(&[84, 84, 56, 40, 64]),
                                pan(20),
                                level(86),
                            ]),
                            Map(&[
                                machine(spec::HATS),
                                note(GmDrum::CLOSED_HAT),
                                knobs(&[92, 6, 90, 64, 64]),
                                CHOKED,
                                level(56),
                            ]),
                            Map(&[
                                machine(spec::HATS),
                                note(GmDrum::OPEN_HAT),
                                knobs(&[84, 64, 90, 64, 64]),
                                CHOKED,
                                level(48),
                            ]),
                            Map(&[
                                machine(spec::RIM),
                                note(GmDrum::RIM),
                                knobs(&[64, 64, 110, 64, 64]),
                                level(58),
                            ]),
                            Map(&[
                                machine(spec::CLAP),
                                note(GmDrum::CLAP),
                                knobs(&[64, 84, 64, 90, 64]),
                                level(72),
                            ]),
                            Map(&[
                                machine(spec::COWBELL),
                                note(GmDrum::COWBELL),
                                knobs(&[64, 64, 64, 90, 64]),
                                level(58),
                            ]),
                        ]),
                    ),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_HIP_HOP_KIT_PRESET,
        Map(&[
            (spec::VOLUME, Whole(75)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::KIT)),
                    (
                        spec::KIT_VOICES,
                        List(&[
                            Map(&[
                                machine(spec::KICK),
                                note(GmDrum::KICK),
                                knobs(&[46, 120, 40, 64, 64]),
                                level(100),
                            ]),
                            Map(&[
                                machine(spec::KICK),
                                (spec::KICK_MODEL, Text(spec::HARD)),
                                note(GmDrum::KICK_2),
                                knobs(&[64, 44, 80, 64, 64]),
                                level(88),
                            ]),
                            Map(&[
                                machine(spec::SNARE),
                                note(GmDrum::SNARE),
                                knobs(&[84, 40, 80, 70, 64]),
                                level(66),
                            ]),
                            Map(&[
                                machine(spec::KARPLUS),
                                note(GmDrum::HIGH_CONGA),
                                knobs(&[64, 64, 64, 20, 64]),
                                level(76),
                            ]),
                            Map(&[
                                machine(spec::TOM),
                                note(GmDrum::LOW_TOM),
                                knobs(&[30, 72, 40, 64, 64]),
                                pan(-20),
                                level(80),
                            ]),
                            Map(&[
                                machine(spec::TOM),
                                note(GmDrum::MID_TOM),
                                knobs(&[50, 72, 40, 64, 64]),
                                level(80),
                            ]),
                            Map(&[
                                machine(spec::TOM),
                                note(GmDrum::HIGH_TOM),
                                knobs(&[72, 72, 40, 64, 64]),
                                pan(20),
                                level(80),
                            ]),
                            Map(&[
                                machine(spec::HATS),
                                note(GmDrum::CLOSED_HAT),
                                knobs(&[96, 5, 84, 90, 64]),
                                CHOKED,
                                level(54),
                            ]),
                            Map(&[
                                machine(spec::HATS),
                                note(GmDrum::OPEN_HAT),
                                knobs(&[84, 50, 84, 64, 64]),
                                CHOKED,
                                level(46),
                            ]),
                            Map(&[
                                machine(spec::RIM),
                                note(GmDrum::RIM),
                                knobs(&[72, 50, 64, 64, 64]),
                                level(52),
                            ]),
                            Map(&[
                                machine(spec::CLAP),
                                note(GmDrum::CLAP),
                                knobs(&[64, 56, 80, 64, 64]),
                                level(70),
                            ]),
                            Map(&[machine(spec::COWBELL), note(GmDrum::COWBELL), level(36)]),
                        ]),
                    ),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_POP_KIT_PRESET,
        Map(&[
            (spec::VOLUME, Whole(95)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::KIT)),
                    (
                        spec::KIT_VOICES,
                        List(&[
                            Map(&[
                                machine(spec::KICK),
                                (spec::KICK_MODEL, Text(spec::HARD)),
                                note(GmDrum::KICK),
                                knobs(&[64, 60, 40, 80, 64]),
                                level(100),
                            ]),
                            Map(&[
                                machine(spec::KICK),
                                note(GmDrum::KICK_2),
                                knobs(&[64, 70, 64, 90, 64]),
                                level(90),
                            ]),
                            Map(&[
                                machine(spec::SNARE),
                                (spec::SNARE_MODEL, Text(spec::GATED)),
                                note(GmDrum::SNARE),
                                knobs(&[60, 100, 70, 64, 64]),
                                level(100),
                            ]),
                            Map(&[machine(spec::KARPLUS), note(GmDrum::HIGH_CONGA), level(56)]),
                            Map(&[
                                machine(spec::TOM),
                                note(GmDrum::LOW_TOM),
                                knobs(&[36, 96, 64, 64, 64]),
                                pan(-20),
                                level(92),
                            ]),
                            Map(&[
                                machine(spec::TOM),
                                note(GmDrum::MID_TOM),
                                knobs(&[60, 96, 64, 64, 64]),
                                level(92),
                            ]),
                            Map(&[
                                machine(spec::TOM),
                                note(GmDrum::HIGH_TOM),
                                knobs(&[84, 96, 64, 64, 64]),
                                pan(20),
                                level(92),
                            ]),
                            Map(&[
                                machine(spec::HATS),
                                note(GmDrum::CLOSED_HAT),
                                knobs(&[84, 16, 60, 64, 64]),
                                CHOKED,
                                level(54),
                            ]),
                            Map(&[
                                machine(spec::HATS),
                                note(GmDrum::OPEN_HAT),
                                knobs(&[70, 116, 84, 64, 64]),
                                CHOKED,
                                level(50),
                            ]),
                            Map(&[machine(spec::RIM), note(GmDrum::RIM), level(54)]),
                            Map(&[
                                machine(spec::CLAP),
                                (spec::CLAP_MODEL, Text(spec::EVEN)),
                                note(GmDrum::CLAP),
                                knobs(&[64, 70, 64, 80, 64]),
                                level(66),
                            ]),
                            Map(&[machine(spec::COWBELL), note(GmDrum::COWBELL), level(44)]),
                        ]),
                    ),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_SOFT_KIT_PRESET,
        Map(&[
            (spec::VOLUME, Whole(130)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::KIT)),
                    (
                        spec::KIT_VOICES,
                        List(&[
                            Map(&[
                                machine(spec::KICK),
                                note(GmDrum::KICK),
                                knobs(&[64, 40, 0, 0, 50]),
                                level(100),
                            ]),
                            Map(&[
                                machine(spec::KICK),
                                note(GmDrum::KICK_2),
                                knobs(&[72, 30, 20, 0, 40]),
                                level(84),
                            ]),
                            Map(&[
                                machine(spec::SNARE),
                                note(GmDrum::SNARE),
                                knobs(&[64, 36, 40, 90, 40]),
                                level(50),
                            ]),
                            Map(&[
                                machine(spec::KARPLUS),
                                note(GmDrum::HIGH_CONGA),
                                knobs(&[64, 64, 40, 0, 64]),
                                level(52),
                            ]),
                            Map(&[
                                machine(spec::TOM),
                                note(GmDrum::LOW_TOM),
                                knobs(&[36, 48, 0, 30, 40]),
                                pan(-20),
                                level(78),
                            ]),
                            Map(&[
                                machine(spec::TOM),
                                note(GmDrum::MID_TOM),
                                knobs(&[60, 48, 0, 30, 40]),
                                level(78),
                            ]),
                            Map(&[
                                machine(spec::TOM),
                                note(GmDrum::HIGH_TOM),
                                knobs(&[84, 48, 0, 30, 40]),
                                pan(20),
                                level(78),
                            ]),
                            Map(&[
                                machine(spec::HATS),
                                note(GmDrum::CLOSED_HAT),
                                knobs(&[84, 8, 10, 64, 64]),
                                CHOKED,
                                level(46),
                            ]),
                            Map(&[
                                machine(spec::HATS),
                                note(GmDrum::OPEN_HAT),
                                knobs(&[84, 48, 10, 64, 64]),
                                CHOKED,
                                level(40),
                            ]),
                            Map(&[
                                machine(spec::RIM),
                                note(GmDrum::RIM),
                                knobs(&[64, 50, 100, 0, 64]),
                                level(56),
                            ]),
                            Map(&[
                                machine(spec::CLAP),
                                note(GmDrum::CLAP),
                                knobs(&[64, 40, 64, 40, 64]),
                                level(44),
                            ]),
                            Map(&[
                                machine(spec::COWBELL),
                                note(GmDrum::COWBELL),
                                knobs(&[64, 64, 30, 30, 64]),
                                level(40),
                            ]),
                        ]),
                    ),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
    SoundPreset::new(
        text::MSG_GLITCH_KIT_PRESET,
        Map(&[
            (spec::VOLUME, Whole(115)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::KIT)),
                    (
                        spec::KIT_VOICES,
                        List(&[
                            Map(&[
                                machine(spec::KICK),
                                (spec::KICK_MODEL, Text(spec::MORPH)),
                                note(GmDrum::KICK),
                                knobs(&[64, 40, 127, 40, 110]),
                                level(100),
                            ]),
                            Map(&[
                                machine(spec::KICK),
                                (spec::KICK_MODEL, Text(spec::HELD)),
                                note(GmDrum::KICK_2),
                                knobs(&[64, 50, 110, 30, 90]),
                                level(100),
                            ]),
                            Map(&[
                                machine(spec::SNARE),
                                (spec::SNARE_MODEL, Text(spec::GATED)),
                                note(GmDrum::SNARE),
                                knobs(&[80, 30, 110, 40, 110]),
                                level(90),
                            ]),
                            Map(&[
                                machine(spec::KARPLUS),
                                note(GmDrum::HIGH_CONGA),
                                knobs(&[64, 64, 110, 127, 100]),
                                level(80),
                            ]),
                            Map(&[
                                machine(spec::TOM),
                                (spec::TOM_MODEL, Text(spec::TRIANGLE)),
                                note(GmDrum::LOW_TOM),
                                knobs(&[36, 50, 80, 100, 110]),
                                pan(-20),
                                level(60),
                            ]),
                            Map(&[
                                machine(spec::TOM),
                                (spec::TOM_MODEL, Text(spec::TRIANGLE)),
                                note(GmDrum::MID_TOM),
                                knobs(&[60, 50, 80, 100, 110]),
                                level(60),
                            ]),
                            Map(&[
                                machine(spec::TOM),
                                (spec::TOM_MODEL, Text(spec::TRIANGLE)),
                                note(GmDrum::HIGH_TOM),
                                knobs(&[84, 50, 80, 100, 110]),
                                pan(20),
                                level(60),
                            ]),
                            Map(&[
                                machine(spec::HATS),
                                note(GmDrum::CLOSED_HAT),
                                knobs(&[100, 6, 127, 110, 64]),
                                CHOKED,
                                level(54),
                            ]),
                            Map(&[
                                machine(spec::HATS),
                                note(GmDrum::OPEN_HAT),
                                knobs(&[70, 60, 127, 100, 90]),
                                CHOKED,
                                level(46),
                            ]),
                            Map(&[
                                machine(spec::RIM),
                                (spec::RIM_MODEL, Text(spec::CLIPPED)),
                                note(GmDrum::RIM),
                                knobs(&[80, 64, 100, 110, 90]),
                                level(58),
                            ]),
                            Map(&[
                                machine(spec::CLAP),
                                (spec::CLAP_MODEL, Text(spec::EVEN)),
                                note(GmDrum::CLAP),
                                knobs(&[64, 30, 20, 64, 100]),
                                level(62),
                            ]),
                            Map(&[
                                machine(spec::COWBELL),
                                note(GmDrum::COWBELL),
                                knobs(&[64, 64, 110, 10, 100]),
                                level(46),
                            ]),
                        ]),
                    ),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    ),
];
