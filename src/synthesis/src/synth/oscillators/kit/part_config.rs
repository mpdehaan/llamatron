// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kit's part config: the whole sound an instrument starts with when it plays MechaDrum as a kit.

use crate::constants::file_format::{FilterSharingWords, SoundWords};
use crate::constants::spec::{self, EFFECTS, FILTER_SHARING, OSCILLATORS};
use crate::PartConfig;

pub(crate) static PART_CONFIG: PartConfig = PartConfig::Map(&[
    (spec::VOICES, PartConfig::Whole(1)),
    (FILTER_SHARING, PartConfig::Text(FilterSharingWords::SHARED)),
    (OSCILLATORS, PartConfig::Map(&[(spec::TYPE, PartConfig::Text(spec::KIT))])),
    (spec::ENV1, PartConfig::Map(&[(spec::TYPE, PartConfig::Text(spec::NONE))])),
    (spec::ENV2, PartConfig::Map(&[(spec::TYPE, PartConfig::Text(spec::NONE))])),
    (spec::ENV3, PartConfig::Map(&[(spec::TYPE, PartConfig::Text(spec::NONE))])),
    (SoundWords::FILTER, PartConfig::Map(&[(spec::TYPE, PartConfig::Text(spec::NONE))])),
    (spec::AMP, PartConfig::Map(&[(spec::TYPE, PartConfig::Text(spec::CLEAN))])),
    (EFFECTS, PartConfig::List(&[])),
    (spec::MATRIX, PartConfig::List(&[])),
]);
