// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The presets of Oh3, its plain sound first.

use super::text;
use crate::constants::file_format::SoundWords;
use crate::constants::spec;
use crate::synth::constants::part_values;
use crate::synth::presets::{SoundPreset, CLEAN_AMP};
use crate::PartConfig::{self, Flag, List, Map, Text, Whole};

const FILTER_ENVELOPE: PartConfig = Map(&[
    (spec::TYPE, Text(spec::ADSR)),
    (spec::ATTACK, Whole(0)),
    (spec::DECAY, Whole(800)),
    (spec::SUSTAIN, Whole(0)),
    (spec::RELEASE, Whole(800)),
]);

const PLAIN_ENVELOPES: (&str, PartConfig) =
    (spec::ENVELOPES, List(&[Map(&[(spec::TYPE, Text(spec::ACID_GATE))]), FILTER_ENVELOPE]));
const PLAIN_FILTER: (&str, PartConfig) = (
    SoundWords::FILTER,
    Map(&[
        (spec::TYPE, Text(spec::DIODE)),
        (spec::CUTOFF, Whole(200)),
        (spec::RESONANCE, Whole(60)),
        (spec::ENV_AMOUNT, Whole(60)),
        (spec::KEY_TRACK, Whole(0)),
        (part_values::CIRCUIT, Text(part_values::MODDED)),
        (spec::FILTER_FM, Whole(40)),
        (spec::DRIVE, Whole(50)),
    ]),
);
const PLAIN_DRIVE: (&str, PartConfig) = (
    spec::EFFECTS,
    List(&[Map(&[
        (spec::EFFECT, Text(spec::DRIVE_EFFECT)),
        (spec::CURVE, Text(spec::HARD)),
        (spec::AMOUNT, Whole(12)),
    ])]),
);

const MODDED_ENVELOPES: (&str, PartConfig) = (
    spec::ENVELOPES,
    List(&[
        Map(&[
            (spec::TYPE, Text(spec::ACID_GATE)),
            (part_values::CIRCUIT, Text(part_values::MODDED)),
        ]),
        FILTER_ENVELOPE,
    ]),
);
const MODDED_FILTER: (&str, PartConfig) = (
    SoundWords::FILTER,
    Map(&[
        (spec::TYPE, Text(spec::DIODE)),
        (spec::CUTOFF, Whole(200)),
        (spec::RESONANCE, Whole(65)),
        (spec::ENV_AMOUNT, Whole(65)),
        (spec::KEY_TRACK, Whole(0)),
        (part_values::CIRCUIT, Text(part_values::MODDED)),
        (spec::FILTER_FM, Whole(80)),
        (spec::DRIVE, Whole(50)),
    ]),
);
const MODDED_DRIVE: (&str, PartConfig) = (
    spec::EFFECTS,
    List(&[Map(&[
        (spec::EFFECT, Text(spec::DRIVE_EFFECT)),
        (spec::CURVE, Text(spec::HARD)),
        (spec::AMOUNT, Whole(25)),
    ])]),
);

/// How far a note's velocity, and its accent, each move the filter's Cutoff and its Resonance, in percent.
const PLAYED_HARDER: PartConfig = Whole(35);
const ROUTES: (&str, PartConfig) = (
    spec::MATRIX,
    List(&[
        Map(&[
            (spec::SOURCE, Text(spec::VELOCITY)),
            (spec::DESTINATION, Text(spec::CUTOFF)),
            (spec::AMOUNT, PLAYED_HARDER),
        ]),
        Map(&[
            (spec::SOURCE, Text(spec::VELOCITY)),
            (spec::DESTINATION, Text(spec::RESONANCE)),
            (spec::AMOUNT, PLAYED_HARDER),
        ]),
        Map(&[
            (spec::SOURCE, Text(spec::ACCENT)),
            (spec::DESTINATION, Text(spec::CUTOFF)),
            (spec::AMOUNT, PLAYED_HARDER),
        ]),
        Map(&[
            (spec::SOURCE, Text(spec::ACCENT)),
            (spec::DESTINATION, Text(spec::RESONANCE)),
            (spec::AMOUNT, PLAYED_HARDER),
        ]),
        Map(&[
            (spec::SOURCE, Text(spec::ENV2)),
            (spec::VIA, Text(spec::ACCENT)),
            (spec::DESTINATION, Text(spec::CUTOFF)),
            (spec::AMOUNT, Whole(10)),
        ]),
    ]),
);

pub(crate) static PRESETS: &[SoundPreset] = &[
    SoundPreset::new(
        text::MSG_SAW_BASS_PRESET,
        Map(&[
            (spec::VOLUME, Whole(61)),
            (spec::VOICES, Whole(1)),
            (spec::GLIDES, Flag(true)),
            (spec::GLIDE, Whole(60)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::OH3)), (spec::ACID_WAVE, Text(spec::SAW))]),
            ),
            PLAIN_ENVELOPES,
            PLAIN_FILTER,
            CLEAN_AMP,
            PLAIN_DRIVE,
            ROUTES,
        ]),
    ),
    SoundPreset::new(
        text::MSG_SQUARE_BASS_PRESET,
        Map(&[
            (spec::VOLUME, Whole(55)),
            (spec::VOICES, Whole(1)),
            (spec::GLIDES, Flag(true)),
            (spec::GLIDE, Whole(60)),
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::OH3)), (spec::ACID_WAVE, Text(spec::SQUARE))]),
            ),
            PLAIN_ENVELOPES,
            PLAIN_FILTER,
            CLEAN_AMP,
            PLAIN_DRIVE,
            ROUTES,
        ]),
    ),
    SoundPreset::new(
        text::MSG_SAW_LEAD_PRESET,
        Map(&[
            (spec::VOLUME, Whole(57)),
            (spec::VOICES, Whole(1)),
            (spec::GLIDES, Flag(true)),
            (spec::GLIDE, Whole(60)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::OH3)),
                    (spec::ACID_WAVE, Text(spec::SAW)),
                    (spec::TUNE, Whole(1200)),
                ]),
            ),
            PLAIN_ENVELOPES,
            PLAIN_FILTER,
            CLEAN_AMP,
            PLAIN_DRIVE,
            ROUTES,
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
            MODDED_ENVELOPES,
            MODDED_FILTER,
            CLEAN_AMP,
            MODDED_DRIVE,
            ROUTES,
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
                    (spec::TUNE, Whole(1200)),
                ]),
            ),
            MODDED_ENVELOPES,
            MODDED_FILTER,
            CLEAN_AMP,
            MODDED_DRIVE,
            ROUTES,
        ]),
    ),
];
