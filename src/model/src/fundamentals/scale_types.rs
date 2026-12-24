// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The scale types in the order the pages step through them, and by category.

use llamatron_music_theory::constants::scales;

use crate::file::constants::file_format;

/// Every kind of scale by its name in a file, in the order a picker lists them, category by category.
pub static SCALE_TYPES_IN_ORDER: &[&str] = &[
    file_format::ChordQualityWords::MAJOR,
    scales::ScaleTypeWords::DORIAN,
    scales::ScaleTypeWords::PHRYGIAN,
    scales::ScaleTypeWords::LYDIAN,
    scales::ScaleTypeWords::MIXOLYDIAN,
    file_format::NamedProgressionWords::MINOR,
    scales::ScaleTypeWords::LOCRIAN,
    scales::ScaleTypeWords::HARMONIC_MINOR,
    scales::ScaleTypeWords::HARMONIC_MAJOR,
    scales::ScaleTypeWords::MELODIC_MINOR,
    scales::ScaleTypeWords::DORIAN_FLAT2,
    scales::ScaleTypeWords::LYDIAN_AUGMENTED,
    scales::ScaleTypeWords::LYDIAN_DOMINANT,
    scales::ScaleTypeWords::MIXOLYDIAN_FLAT6,
    scales::ScaleTypeWords::LOCRIAN_NATURAL2,
    scales::ScaleTypeWords::ALTERED,
    scales::ScaleTypeWords::MAJOR_PENTATONIC,
    scales::ScaleTypeWords::MINOR_PENTATONIC,
    scales::ScaleTypeWords::BLUES,
    scales::ScaleTypeWords::MAJOR_BLUES,
    scales::ScaleTypeWords::EGYPTIAN,
    scales::ScaleTypeWords::WHOLE_TONE,
    scales::ScaleTypeWords::WHOLE_HALF_DIMINISHED,
    scales::ScaleTypeWords::HALF_WHOLE_DIMINISHED,
    file_format::ChordQualityWords::AUGMENTED,
    scales::ScaleTypeWords::CHROMATIC,
    scales::ScaleTypeWords::BEBOP_DOMINANT,
    scales::ScaleTypeWords::BEBOP_MAJOR,
    scales::ScaleTypeWords::PROMETHEUS,
    scales::ScaleTypeWords::PHRYGIAN_DOMINANT,
    scales::ScaleTypeWords::DOUBLE_HARMONIC,
    scales::ScaleTypeWords::HUNGARIAN_MINOR,
    scales::ScaleTypeWords::HUNGARIAN_MAJOR,
    scales::ScaleTypeWords::UKRAINIAN_DORIAN,
    scales::ScaleTypeWords::PERSIAN,
    scales::ScaleTypeWords::NEAPOLITAN_MINOR,
    scales::ScaleTypeWords::NEAPOLITAN_MAJOR,
    scales::ScaleTypeWords::ENIGMATIC,
    scales::ScaleTypeWords::HIRAJOSHI,
    scales::ScaleTypeWords::IN_SEN,
    scales::ScaleTypeWords::IWATO,
    scales::ScaleTypeWords::KUMOI,
    scales::ScaleTypeWords::YO,
    scales::ScaleTypeWords::RYUKYU,
    scales::ScaleTypeWords::TODI,
    scales::ScaleTypeWords::MARWA,
    scales::ScaleTypeWords::PURVI,
];

/// The seven modes of the major scale: the major scale's own notes from each of them up, the major scale the first.
pub(crate) static MAJOR_SCALE_MODES: &[&str] = &[
    file_format::ChordQualityWords::MAJOR,
    scales::ScaleTypeWords::DORIAN,
    scales::ScaleTypeWords::PHRYGIAN,
    scales::ScaleTypeWords::LYDIAN,
    scales::ScaleTypeWords::MIXOLYDIAN,
    file_format::NamedProgressionWords::MINOR,
    scales::ScaleTypeWords::LOCRIAN,
];

/// The scale types in the categories the Chord dialog offers, each category by its name, the common ones first.
pub static SCALE_CATEGORIES: &[(&str, &[&str])] = &[
    (
        "Common",
        &[
            file_format::NamedProgressionWords::MINOR,
            file_format::ChordQualityWords::MAJOR,
            scales::ScaleTypeWords::HARMONIC_MINOR,
            scales::ScaleTypeWords::MELODIC_MINOR,
            scales::ScaleTypeWords::MIXOLYDIAN,
            scales::ScaleTypeWords::DORIAN,
        ],
    ),
    ("Modes", MAJOR_SCALE_MODES),
    (
        "Harm. & Melodic",
        &[
            scales::ScaleTypeWords::HARMONIC_MINOR,
            scales::ScaleTypeWords::HARMONIC_MAJOR,
            scales::ScaleTypeWords::MELODIC_MINOR,
            scales::ScaleTypeWords::DORIAN_FLAT2,
            scales::ScaleTypeWords::LYDIAN_AUGMENTED,
            scales::ScaleTypeWords::LYDIAN_DOMINANT,
            scales::ScaleTypeWords::MIXOLYDIAN_FLAT6,
            scales::ScaleTypeWords::LOCRIAN_NATURAL2,
            scales::ScaleTypeWords::ALTERED,
        ],
    ),
    (
        "Pent. & Blues",
        &[
            scales::ScaleTypeWords::MAJOR_PENTATONIC,
            scales::ScaleTypeWords::MINOR_PENTATONIC,
            scales::ScaleTypeWords::BLUES,
            scales::ScaleTypeWords::MAJOR_BLUES,
            scales::ScaleTypeWords::EGYPTIAN,
        ],
    ),
    (
        "Symmetric",
        &[
            scales::ScaleTypeWords::WHOLE_TONE,
            scales::ScaleTypeWords::WHOLE_HALF_DIMINISHED,
            scales::ScaleTypeWords::HALF_WHOLE_DIMINISHED,
            file_format::ChordQualityWords::AUGMENTED,
            scales::ScaleTypeWords::CHROMATIC,
        ],
    ),
    (
        "Jazz",
        &[
            scales::ScaleTypeWords::BEBOP_DOMINANT,
            scales::ScaleTypeWords::BEBOP_MAJOR,
            scales::ScaleTypeWords::PROMETHEUS,
        ],
    ),
    (
        "Mid-East/Europe",
        &[
            scales::ScaleTypeWords::PHRYGIAN_DOMINANT,
            scales::ScaleTypeWords::DOUBLE_HARMONIC,
            scales::ScaleTypeWords::HUNGARIAN_MINOR,
            scales::ScaleTypeWords::HUNGARIAN_MAJOR,
            scales::ScaleTypeWords::UKRAINIAN_DORIAN,
            scales::ScaleTypeWords::PERSIAN,
            scales::ScaleTypeWords::NEAPOLITAN_MINOR,
            scales::ScaleTypeWords::NEAPOLITAN_MAJOR,
            scales::ScaleTypeWords::ENIGMATIC,
        ],
    ),
    (
        "East Asia",
        &[
            scales::ScaleTypeWords::HIRAJOSHI,
            scales::ScaleTypeWords::IN_SEN,
            scales::ScaleTypeWords::IWATO,
            scales::ScaleTypeWords::KUMOI,
            scales::ScaleTypeWords::YO,
            scales::ScaleTypeWords::RYUKYU,
        ],
    ),
    (
        "India",
        &[
            scales::ScaleTypeWords::TODI,
            scales::ScaleTypeWords::MARWA,
            scales::ScaleTypeWords::PURVI,
        ],
    ),
];
