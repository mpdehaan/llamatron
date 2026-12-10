// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Oh3's preset: the whole sound an instrument starts with when it plays Oh3.

use crate::constants::file_format::{FilterSharing, SoundSetting};
use crate::constants::spec::{self, EFFECT, EFFECTS, FILTER_SHARING, OSCILLATORS};
use crate::Preset;

pub static PRESET: Preset = Preset::Map(&[
    (spec::VOICES, Preset::Whole(1)),
    (SoundSetting::LEGATO, Preset::Flag(true)),
    (spec::GLIDE, Preset::Whole(60)),
    (FILTER_SHARING, Preset::Text(FilterSharing::PER_NOTE)),
    (
        OSCILLATORS,
        Preset::Map(&[
            (spec::TYPE, Preset::Text(spec::OH3)),
            (spec::ACID_WAVE, Preset::Text(spec::SAW)),
        ]),
    ),
    (spec::ENV1, Preset::Map(&[(spec::TYPE, Preset::Text(spec::ACID_GATE))])),
    (
        spec::ENV2,
        Preset::Map(&[
            (spec::TYPE, Preset::Text(spec::ADSR)),
            (spec::ATTACK, Preset::Whole(0)),
            (spec::HOLD, Preset::Whole(0)),
            (spec::DECAY, Preset::Whole(400)),
            (spec::SNAP, Preset::Whole(0)),
            (spec::SUSTAIN, Preset::Whole(0)),
            (spec::RELEASE, Preset::Whole(400)),
        ]),
    ),
    (
        spec::ENV3,
        Preset::Map(&[
            (spec::TYPE, Preset::Text(spec::ADSR)),
            (spec::ATTACK, Preset::Whole(0)),
            (spec::HOLD, Preset::Whole(0)),
            (spec::DECAY, Preset::Whole(10)),
            (spec::SNAP, Preset::Whole(0)),
            (spec::SUSTAIN, Preset::Whole(0)),
            (spec::RELEASE, Preset::Whole(10)),
        ]),
    ),
    (
        SoundSetting::FILTER,
        Preset::Map(&[
            (spec::TYPE, Preset::Text(spec::DIODE)),
            (spec::CUTOFF, Preset::Whole(400)),
            (spec::RESONANCE, Preset::Whole(70)),
            (spec::ENV_AMOUNT, Preset::Whole(45)),
            (spec::KEY_TRACK, Preset::Whole(0)),
            (spec::DRIVE, Preset::Whole(0)),
        ]),
    ),
    (
        EFFECTS,
        Preset::List(&[Preset::Map(&[
            (EFFECT, Preset::Text(spec::DRIVE_EFFECT)),
            (spec::CURVE, Preset::Text(spec::SOFT)),
            (spec::AMOUNT, Preset::Whole(8)),
        ])]),
    ),
    (spec::MATRIX, Preset::List(&[])),
]);
