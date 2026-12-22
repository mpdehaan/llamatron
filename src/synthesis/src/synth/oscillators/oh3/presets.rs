// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The presets of Oh3, its plain sound first.

use super::text;
use crate::constants::file_format::SoundWords;
use crate::constants::spec;
use crate::synth::constants::part_values;
use crate::synth::presets::{SoundPreset, CLEAN_AMP, NO_PART};
use crate::PartConfig::{Flag, List, Map, Text, Whole};

pub(crate) static PRESETS: &[SoundPreset] = &[
    SoundPreset::new(
        text::MSG_SAW_BASS_PRESET,
        Map(&[
            (spec::VOLUME, Whole(98)),
            (spec::VOICES, Whole(1)),
            (spec::GLIDES, Flag(true)),
            (spec::GLIDE, Whole(60)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::OH3)), (spec::ACID_WAVE, Text(spec::SAW))]),
            ),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[(spec::TYPE, Text(spec::ACID_GATE))]),
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(0)),
                        (spec::DECAY, Whole(400)),
                        (spec::SUSTAIN, Whole(0)),
                        (spec::RELEASE, Whole(400)),
                    ]),
                    NO_PART,
                ]),
            ),
            (
                SoundWords::FILTER,
                Map(&[
                    (spec::TYPE, Text(spec::DIODE)),
                    (spec::CUTOFF, Whole(400)),
                    (spec::RESONANCE, Whole(45)),
                    (spec::ENV_AMOUNT, Whole(45)),
                    (spec::KEY_TRACK, Whole(0)),
                ]),
            ),
            CLEAN_AMP,
            (
                spec::EFFECTS,
                List(&[Map(&[
                    (spec::EFFECT, Text(spec::DRIVE_EFFECT)),
                    (spec::CURVE, Text(spec::SOFT)),
                    (spec::AMOUNT, Whole(8)),
                ])]),
            ),
            (
                spec::MATRIX,
                List(&[
                    Map(&[
                        (spec::SOURCE, Text(spec::ENV2)),
                        (spec::VIA, Text(spec::ACCENT)),
                        (spec::DESTINATION, Text(spec::CUTOFF)),
                        (spec::AMOUNT, Whole(59)),
                    ]),
                    Map(&[
                        (spec::SOURCE, Text(spec::VELOCITY)),
                        (spec::VIA, Text(spec::ACCENT)),
                        (spec::DESTINATION, Text(spec::RESONANCE)),
                        (spec::AMOUNT, Whole(50)),
                    ]),
                ]),
            ),
        ]),
    ),
    SoundPreset::new(
        text::MSG_SQUARE_BASS_PRESET,
        Map(&[
            (spec::VOLUME, Whole(76)),
            (spec::VOICES, Whole(1)),
            (spec::GLIDES, Flag(true)),
            (spec::GLIDE, Whole(60)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::OH3)), (spec::ACID_WAVE, Text(spec::SQUARE))]),
            ),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[(spec::TYPE, Text(spec::ACID_GATE))]),
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(0)),
                        (spec::DECAY, Whole(400)),
                        (spec::SUSTAIN, Whole(0)),
                        (spec::RELEASE, Whole(400)),
                    ]),
                    NO_PART,
                ]),
            ),
            (
                SoundWords::FILTER,
                Map(&[
                    (spec::TYPE, Text(spec::DIODE)),
                    (spec::CUTOFF, Whole(400)),
                    (spec::RESONANCE, Whole(45)),
                    (spec::ENV_AMOUNT, Whole(45)),
                    (spec::KEY_TRACK, Whole(0)),
                ]),
            ),
            CLEAN_AMP,
            (
                spec::EFFECTS,
                List(&[Map(&[
                    (spec::EFFECT, Text(spec::DRIVE_EFFECT)),
                    (spec::CURVE, Text(spec::SOFT)),
                    (spec::AMOUNT, Whole(8)),
                ])]),
            ),
            (
                spec::MATRIX,
                List(&[
                    Map(&[
                        (spec::SOURCE, Text(spec::ENV2)),
                        (spec::VIA, Text(spec::ACCENT)),
                        (spec::DESTINATION, Text(spec::CUTOFF)),
                        (spec::AMOUNT, Whole(59)),
                    ]),
                    Map(&[
                        (spec::SOURCE, Text(spec::VELOCITY)),
                        (spec::VIA, Text(spec::ACCENT)),
                        (spec::DESTINATION, Text(spec::RESONANCE)),
                        (spec::AMOUNT, Whole(50)),
                    ]),
                ]),
            ),
        ]),
    ),
    SoundPreset::new(
        text::MSG_SAW_LEAD_PRESET,
        Map(&[
            (spec::VOLUME, Whole(77)),
            (spec::VOICES, Whole(1)),
            (spec::GLIDES, Flag(true)),
            (spec::GLIDE, Whole(60)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::OH3)),
                    (spec::ACID_WAVE, Text(spec::SAW)),
                    (spec::TUNING, Whole(12)),
                ]),
            ),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[(spec::TYPE, Text(spec::ACID_GATE))]),
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(0)),
                        (spec::DECAY, Whole(600)),
                        (spec::SUSTAIN, Whole(0)),
                        (spec::RELEASE, Whole(600)),
                    ]),
                    NO_PART,
                ]),
            ),
            (
                SoundWords::FILTER,
                Map(&[
                    (spec::TYPE, Text(spec::DIODE)),
                    (spec::CUTOFF, Whole(800)),
                    (spec::RESONANCE, Whole(50)),
                    (spec::ENV_AMOUNT, Whole(60)),
                    (spec::KEY_TRACK, Whole(0)),
                ]),
            ),
            CLEAN_AMP,
            (
                spec::EFFECTS,
                List(&[Map(&[
                    (spec::EFFECT, Text(spec::DRIVE_EFFECT)),
                    (spec::CURVE, Text(spec::SOFT)),
                    (spec::AMOUNT, Whole(8)),
                ])]),
            ),
            (
                spec::MATRIX,
                List(&[
                    Map(&[
                        (spec::SOURCE, Text(spec::ENV2)),
                        (spec::VIA, Text(spec::ACCENT)),
                        (spec::DESTINATION, Text(spec::CUTOFF)),
                        (spec::AMOUNT, Whole(32)),
                    ]),
                    Map(&[
                        (spec::SOURCE, Text(spec::VELOCITY)),
                        (spec::VIA, Text(spec::ACCENT)),
                        (spec::DESTINATION, Text(spec::RESONANCE)),
                        (spec::AMOUNT, Whole(50)),
                    ]),
                ]),
            ),
        ]),
    ),
    SoundPreset::new(
        text::MSG_MODDED_BASS_PRESET,
        Map(&[
            (spec::VOLUME, Whole(51)),
            (spec::VOICES, Whole(1)),
            (spec::GLIDES, Flag(true)),
            (spec::GLIDE, Whole(60)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::OH3)), (spec::ACID_WAVE, Text(spec::SAW))]),
            ),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[
                        (spec::TYPE, Text(spec::ACID_GATE)),
                        (part_values::CIRCUIT, Text(part_values::MODDED)),
                    ]),
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(0)),
                        (spec::DECAY, Whole(800)),
                        (spec::SUSTAIN, Whole(0)),
                        (spec::RELEASE, Whole(800)),
                    ]),
                    NO_PART,
                ]),
            ),
            (
                SoundWords::FILTER,
                Map(&[
                    (spec::TYPE, Text(spec::DIODE)),
                    (spec::CUTOFF, Whole(400)),
                    (spec::RESONANCE, Whole(55)),
                    (spec::ENV_AMOUNT, Whole(55)),
                    (spec::KEY_TRACK, Whole(0)),
                    (part_values::CIRCUIT, Text(part_values::MODDED)),
                    (spec::FILTER_FM, Whole(80)),
                    (spec::DRIVE, Whole(50)),
                ]),
            ),
            CLEAN_AMP,
            (
                spec::EFFECTS,
                List(&[Map(&[
                    (spec::EFFECT, Text(spec::DRIVE_EFFECT)),
                    (spec::CURVE, Text(spec::HARD)),
                    (spec::AMOUNT, Whole(25)),
                ])]),
            ),
            (
                spec::MATRIX,
                List(&[
                    Map(&[
                        (spec::SOURCE, Text(spec::ENV2)),
                        (spec::VIA, Text(spec::ACCENT)),
                        (spec::DESTINATION, Text(spec::CUTOFF)),
                        (spec::AMOUNT, Whole(52)),
                    ]),
                    Map(&[
                        (spec::SOURCE, Text(spec::VELOCITY)),
                        (spec::VIA, Text(spec::ACCENT)),
                        (spec::DESTINATION, Text(spec::RESONANCE)),
                        (spec::AMOUNT, Whole(45)),
                    ]),
                ]),
            ),
        ]),
    ),
    SoundPreset::new(
        text::MSG_MODDED_LEAD_PRESET,
        Map(&[
            (spec::VOLUME, Whole(44)),
            (spec::VOICES, Whole(1)),
            (spec::GLIDES, Flag(true)),
            (spec::GLIDE, Whole(60)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::OH3)),
                    (spec::ACID_WAVE, Text(spec::SQUARE)),
                    (spec::TUNING, Whole(12)),
                ]),
            ),
            (
                spec::ENVELOPES,
                List(&[
                    Map(&[
                        (spec::TYPE, Text(spec::ACID_GATE)),
                        (part_values::CIRCUIT, Text(part_values::MODDED)),
                    ]),
                    Map(&[
                        (spec::TYPE, Text(spec::ADSR)),
                        (spec::ATTACK, Whole(0)),
                        (spec::DECAY, Whole(600)),
                        (spec::SUSTAIN, Whole(0)),
                        (spec::RELEASE, Whole(600)),
                    ]),
                    NO_PART,
                ]),
            ),
            (
                SoundWords::FILTER,
                Map(&[
                    (spec::TYPE, Text(spec::DIODE)),
                    (spec::CUTOFF, Whole(800)),
                    (spec::RESONANCE, Whole(60)),
                    (spec::ENV_AMOUNT, Whole(65)),
                    (spec::KEY_TRACK, Whole(0)),
                    (part_values::CIRCUIT, Text(part_values::MODDED)),
                    (spec::FILTER_FM, Whole(80)),
                    (spec::DRIVE, Whole(50)),
                ]),
            ),
            CLEAN_AMP,
            (
                spec::EFFECTS,
                List(&[Map(&[
                    (spec::EFFECT, Text(spec::DRIVE_EFFECT)),
                    (spec::CURVE, Text(spec::HARD)),
                    (spec::AMOUNT, Whole(25)),
                ])]),
            ),
            (
                spec::MATRIX,
                List(&[
                    Map(&[
                        (spec::SOURCE, Text(spec::ENV2)),
                        (spec::VIA, Text(spec::ACCENT)),
                        (spec::DESTINATION, Text(spec::CUTOFF)),
                        (spec::AMOUNT, Whole(29)),
                    ]),
                    Map(&[
                        (spec::SOURCE, Text(spec::VELOCITY)),
                        (spec::VIA, Text(spec::ACCENT)),
                        (spec::DESTINATION, Text(spec::RESONANCE)),
                        (spec::AMOUNT, Whole(40)),
                    ]),
                ]),
            ),
        ]),
    ),
];
