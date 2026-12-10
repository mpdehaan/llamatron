// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asheville's preset: the whole sound an instrument starts with when it plays Asheville.

use crate::constants::file_format::{FilterSharing, SoundSetting};
use crate::constants::spec::{self, EFFECTS, FILTER_SHARING, OSCILLATORS};
use crate::Preset;

pub static PRESET: Preset = Preset::Map(&[
    (spec::VOICES, Preset::Whole(1)),
    (spec::GLIDE, Preset::Whole(0)),
    (FILTER_SHARING, Preset::Text(FilterSharing::PER_NOTE)),
    (OSCILLATORS, Preset::Map(&[(spec::TYPE, Preset::Text(spec::ASHEVILLE))])),
    (
        spec::ENV1,
        Preset::Map(&[
            (spec::TYPE, Preset::Text(spec::ADSR)),
            (spec::ATTACK, Preset::Whole(2)),
            (spec::HOLD, Preset::Whole(0)),
            (spec::DECAY, Preset::Whole(600)),
            (spec::SNAP, Preset::Whole(0)),
            (spec::SUSTAIN, Preset::Whole(80)),
            (spec::RELEASE, Preset::Whole(200)),
        ]),
    ),
    (
        spec::ENV2,
        Preset::Map(&[
            (spec::TYPE, Preset::Text(spec::ADSR)),
            (spec::ATTACK, Preset::Whole(2)),
            (spec::HOLD, Preset::Whole(0)),
            (spec::DECAY, Preset::Whole(400)),
            (spec::SNAP, Preset::Whole(0)),
            (spec::SUSTAIN, Preset::Whole(30)),
            (spec::RELEASE, Preset::Whole(300)),
        ]),
    ),
    (spec::ENV3, Preset::Map(&[(spec::TYPE, Preset::Text(spec::NONE))])),
    (
        SoundSetting::FILTER,
        Preset::Map(&[
            (spec::TYPE, Preset::Text(spec::LADDER)),
            (spec::CUTOFF, Preset::Whole(900)),
            (spec::RESONANCE, Preset::Whole(30)),
            (spec::SLOPE, Preset::Whole(24)),
            (spec::ENV_AMOUNT, Preset::Whole(55)),
            (spec::KEY_TRACK, Preset::Whole(33)),
            (spec::DRIVE, Preset::Whole(10)),
        ]),
    ),
    (spec::AMP, Preset::Map(&[(spec::TYPE, Preset::Text(spec::TRANSISTOR))])),
    (EFFECTS, Preset::List(&[])),
    (spec::MATRIX, Preset::List(&[])),
]);
