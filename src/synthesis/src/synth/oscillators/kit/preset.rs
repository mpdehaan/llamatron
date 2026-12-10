// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kit's preset: the whole sound an instrument starts with when it plays MechaDrum as a kit.

use crate::constants::file_format::{FilterSharing, SoundSetting};
use crate::constants::spec::{self, EFFECTS, FILTER_SHARING, OSCILLATORS};
use crate::Preset;

pub static PRESET: Preset = Preset::Map(&[
    (spec::VOICES, Preset::Whole(1)),
    (FILTER_SHARING, Preset::Text(FilterSharing::SHARED)),
    (OSCILLATORS, Preset::Map(&[(spec::TYPE, Preset::Text(spec::KIT))])),
    (spec::ENV1, Preset::Map(&[(spec::TYPE, Preset::Text(spec::NONE))])),
    (spec::ENV2, Preset::Map(&[(spec::TYPE, Preset::Text(spec::NONE))])),
    (spec::ENV3, Preset::Map(&[(spec::TYPE, Preset::Text(spec::NONE))])),
    (SoundSetting::FILTER, Preset::Map(&[(spec::TYPE, Preset::Text(spec::NONE))])),
    (spec::AMP, Preset::Map(&[(spec::TYPE, Preset::Text(spec::CLEAN))])),
    (EFFECTS, Preset::List(&[])),
    (spec::MATRIX, Preset::List(&[])),
]);
