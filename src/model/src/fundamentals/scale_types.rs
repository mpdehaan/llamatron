// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The scale types that are modes of the major scale.

use llamatron_music_theory::constants::scales;

use crate::file::constants::file_format;

/// The seven modes of the major scale: the major scale's own notes from each of them up, the major scale the first.
pub(crate) static MAJOR_SCALE_MODES: &[&str] = &[
    file_format::ChordQualityWords::MAJOR,
    scales::ScaleTypeWords::DORIAN,
    scales::ScaleTypeWords::PHRYGIAN,
    scales::ScaleTypeWords::LYDIAN,
    scales::ScaleTypeWords::MIXOLYDIAN,
    scales::ScaleTypeWords::MINOR,
    scales::ScaleTypeWords::LOCRIAN,
];
