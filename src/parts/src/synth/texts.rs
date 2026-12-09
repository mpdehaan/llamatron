// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the instrument page shows for the synth as a whole: its parts' names and headings, its glide shapes
//! and its filter sharings, each by its word in the file.

use crate::names::file_format;

pub static MSG_FILTER_SHARING_NAMES: &[(&str, &str)] = &[
    (file_format::FilterSharing::PER_NOTE, "Per note"),
    (file_format::FilterSharing::SHARED, "Shared"),
];
pub static MSG_GLIDE_SHAPE_NAMES: &[(&str, &str)] = &[
    (file_format::GlideShape::FIXED_LOG, "fixed log"),
    (file_format::GlideShape::FIXED_LINEAR, "fixed linear"),
    (file_format::GlideShape::LINEAR, "linear"),
];
pub static MSG_PART_NAMES: &[(&str, &str)] = &[
    (file_format::SoundSetting::OSCILLATORS, "Osc"),
    (file_format::SoundPart::ENV1, "Env 1"),
    (file_format::SoundPart::ENV2, "Env 2"),
    (file_format::SoundPart::ENV3, "Env 3"),
    (file_format::SoundSetting::FILTER, "Filter"),
    (file_format::MatrixDestination::AMP, "Amp"),
];
pub static MSG_PART_HEADINGS: &[(&str, &str)] = &[
    (file_format::SoundSetting::OSCILLATORS, "Oscillators"),
    (file_format::SoundPart::ENV1, "Env 1 (amp)"),
    (file_format::SoundPart::ENV2, "Env 2 (filter)"),
    (file_format::SoundPart::ENV3, "Env 3"),
    (file_format::SoundSetting::FILTER, "Filter"),
    (file_format::MatrixDestination::AMP, "Amp"),
];
