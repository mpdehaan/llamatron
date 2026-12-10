// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Pocket's preset: the whole sound an instrument starts with when it plays Pocket.

use crate::constants::file_format::{FilterSharing, SoundSetting};
use crate::constants::spec::{self, EFFECTS, FILTER_SHARING, OSCILLATORS};
use crate::Preset;

pub static PRESET: Preset = Preset::Map(&[
    (spec::VOICES, Preset::Whole(1)),
    (SoundSetting::LEGATO, Preset::Flag(false)),
    (spec::GLIDE, Preset::Whole(0)),
    (FILTER_SHARING, Preset::Text(FilterSharing::SHARED)),
    (OSCILLATORS, Preset::Map(&[(spec::TYPE, Preset::Text(spec::POCKET))])),
    (spec::ENV1, Preset::Map(&[(spec::TYPE, Preset::Text(spec::CHIP_STEPS))])),
    (
        spec::ENV2,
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
    (SoundSetting::FILTER, Preset::Map(&[(spec::TYPE, Preset::Text(spec::NONE))])),
    (spec::AMP, Preset::Map(&[(spec::TYPE, Preset::Text(spec::CLEAN))])),
    (EFFECTS, Preset::List(&[])),
    (spec::MATRIX, Preset::List(&[])),
]);
