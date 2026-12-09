// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The scale types in the order the pages step through them, and by category.

use llamatron_model::file::constants::file_format;
use llamatron_music_theory::constants::scales;

/// Every kind of scale by its name in a file, in the order the tracker lists them, category by category.
pub static SCALE_TYPES_IN_ORDER: &[&str] = &[
    file_format::Quality::MAJOR,
    scales::ScaleKind::DORIAN,
    scales::ScaleKind::PHRYGIAN,
    scales::ScaleKind::LYDIAN,
    scales::ScaleKind::MIXOLYDIAN,
    file_format::NamedProgression::MINOR,
    scales::ScaleKind::LOCRIAN,
    scales::ScaleKind::HARMONIC_MINOR,
    scales::ScaleKind::HARMONIC_MAJOR,
    scales::ScaleKind::MELODIC_MINOR,
    scales::ScaleKind::DORIAN_FLAT2,
    scales::ScaleKind::LYDIAN_AUGMENTED,
    scales::ScaleKind::LYDIAN_DOMINANT,
    scales::ScaleKind::MIXOLYDIAN_FLAT6,
    scales::ScaleKind::LOCRIAN_NATURAL2,
    scales::ScaleKind::ALTERED,
    scales::ScaleKind::MAJOR_PENTATONIC,
    scales::ScaleKind::MINOR_PENTATONIC,
    scales::ScaleKind::BLUES,
    scales::ScaleKind::MAJOR_BLUES,
    scales::ScaleKind::EGYPTIAN,
    scales::ScaleKind::WHOLE_TONE,
    scales::ScaleKind::WHOLE_HALF_DIMINISHED,
    scales::ScaleKind::HALF_WHOLE_DIMINISHED,
    file_format::Quality::AUGMENTED,
    scales::ScaleKind::CHROMATIC,
    scales::ScaleKind::BEBOP_DOMINANT,
    scales::ScaleKind::BEBOP_MAJOR,
    scales::ScaleKind::PROMETHEUS,
    scales::ScaleKind::PHRYGIAN_DOMINANT,
    scales::ScaleKind::DOUBLE_HARMONIC,
    scales::ScaleKind::HUNGARIAN_MINOR,
    scales::ScaleKind::HUNGARIAN_MAJOR,
    scales::ScaleKind::UKRAINIAN_DORIAN,
    scales::ScaleKind::PERSIAN,
    scales::ScaleKind::NEAPOLITAN_MINOR,
    scales::ScaleKind::NEAPOLITAN_MAJOR,
    scales::ScaleKind::ENIGMATIC,
    scales::ScaleKind::HIRAJOSHI,
    scales::ScaleKind::IN_SEN,
    scales::ScaleKind::IWATO,
    scales::ScaleKind::KUMOI,
    scales::ScaleKind::YO,
    scales::ScaleKind::RYUKYU,
    scales::ScaleKind::TODI,
    scales::ScaleKind::MARWA,
    scales::ScaleKind::PURVI,
];

/// The scale types in the categories the Chord dialog offers, each category by its name, the common ones first.
pub static SCALE_CATEGORIES: &[(&str, &[&str])] = &[
    (
        "Common",
        &[
            file_format::NamedProgression::MINOR,
            file_format::Quality::MAJOR,
            scales::ScaleKind::HARMONIC_MINOR,
            scales::ScaleKind::MELODIC_MINOR,
            scales::ScaleKind::MIXOLYDIAN,
            scales::ScaleKind::DORIAN,
        ],
    ),
    (
        "Modes",
        &[
            file_format::Quality::MAJOR,
            scales::ScaleKind::DORIAN,
            scales::ScaleKind::PHRYGIAN,
            scales::ScaleKind::LYDIAN,
            scales::ScaleKind::MIXOLYDIAN,
            file_format::NamedProgression::MINOR,
            scales::ScaleKind::LOCRIAN,
        ],
    ),
    (
        "Harm. & Melodic",
        &[
            scales::ScaleKind::HARMONIC_MINOR,
            scales::ScaleKind::HARMONIC_MAJOR,
            scales::ScaleKind::MELODIC_MINOR,
            scales::ScaleKind::DORIAN_FLAT2,
            scales::ScaleKind::LYDIAN_AUGMENTED,
            scales::ScaleKind::LYDIAN_DOMINANT,
            scales::ScaleKind::MIXOLYDIAN_FLAT6,
            scales::ScaleKind::LOCRIAN_NATURAL2,
            scales::ScaleKind::ALTERED,
        ],
    ),
    (
        "Pent. & Blues",
        &[
            scales::ScaleKind::MAJOR_PENTATONIC,
            scales::ScaleKind::MINOR_PENTATONIC,
            scales::ScaleKind::BLUES,
            scales::ScaleKind::MAJOR_BLUES,
            scales::ScaleKind::EGYPTIAN,
        ],
    ),
    (
        "Symmetric",
        &[
            scales::ScaleKind::WHOLE_TONE,
            scales::ScaleKind::WHOLE_HALF_DIMINISHED,
            scales::ScaleKind::HALF_WHOLE_DIMINISHED,
            file_format::Quality::AUGMENTED,
            scales::ScaleKind::CHROMATIC,
        ],
    ),
    (
        "Jazz",
        &[
            scales::ScaleKind::BEBOP_DOMINANT,
            scales::ScaleKind::BEBOP_MAJOR,
            scales::ScaleKind::PROMETHEUS,
        ],
    ),
    (
        "Mid-East/Europe",
        &[
            scales::ScaleKind::PHRYGIAN_DOMINANT,
            scales::ScaleKind::DOUBLE_HARMONIC,
            scales::ScaleKind::HUNGARIAN_MINOR,
            scales::ScaleKind::HUNGARIAN_MAJOR,
            scales::ScaleKind::UKRAINIAN_DORIAN,
            scales::ScaleKind::PERSIAN,
            scales::ScaleKind::NEAPOLITAN_MINOR,
            scales::ScaleKind::NEAPOLITAN_MAJOR,
            scales::ScaleKind::ENIGMATIC,
        ],
    ),
    (
        "East Asia",
        &[
            scales::ScaleKind::HIRAJOSHI,
            scales::ScaleKind::IN_SEN,
            scales::ScaleKind::IWATO,
            scales::ScaleKind::KUMOI,
            scales::ScaleKind::YO,
            scales::ScaleKind::RYUKYU,
        ],
    ),
    ("India", &[scales::ScaleKind::TODI, scales::ScaleKind::MARWA, scales::ScaleKind::PURVI]),
];
