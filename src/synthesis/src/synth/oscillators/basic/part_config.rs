// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Basic's part config: the whole sound an instrument starts with when it plays Basic.

use crate::constants::file_format::{FilterSharingWords, SoundWords};
use crate::constants::spec::{self, EFFECTS, FILTER_SHARING, OSCILLATORS};
use crate::PartConfig;

pub(crate) static PART_CONFIG: PartConfig = PartConfig::Map(&[
    (spec::VOICES, PartConfig::Whole(4)),
    (SoundWords::LEGATO, PartConfig::Flag(false)),
    (spec::GLIDE, PartConfig::Whole(0)),
    (FILTER_SHARING, PartConfig::Text(FilterSharingWords::PER_NOTE)),
    (OSCILLATORS, PartConfig::Map(&[(spec::TYPE, PartConfig::Text(spec::BASIC))])),
    (spec::ENV1, PartConfig::Map(&[(spec::TYPE, PartConfig::Text(spec::ADSR))])),
    (
        spec::ENV2,
        PartConfig::Map(&[
            (spec::TYPE, PartConfig::Text(spec::ADSR)),
            (spec::ATTACK, PartConfig::Whole(0)),
            (spec::DECAY, PartConfig::Whole(250)),
            (spec::SUSTAIN, PartConfig::Whole(20)),
        ]),
    ),
    (
        spec::ENV3,
        PartConfig::Map(&[
            (spec::TYPE, PartConfig::Text(spec::ADSR)),
            (spec::ATTACK, PartConfig::Whole(0)),
            (spec::HOLD, PartConfig::Whole(0)),
            (spec::DECAY, PartConfig::Whole(10)),
            (spec::SNAP, PartConfig::Whole(0)),
            (spec::SUSTAIN, PartConfig::Whole(0)),
            (spec::RELEASE, PartConfig::Whole(10)),
        ]),
    ),
    (SoundWords::FILTER, PartConfig::Map(&[(spec::TYPE, PartConfig::Text(spec::LADDER))])),
    (spec::AMP, PartConfig::Map(&[(spec::TYPE, PartConfig::Text(spec::CLEAN))])),
    (EFFECTS, PartConfig::List(&[])),
    (spec::MATRIX, PartConfig::List(&[])),
]);
