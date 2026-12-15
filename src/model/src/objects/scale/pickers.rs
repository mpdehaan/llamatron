// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a scale's pickers lay out their choices: the kinds on two pages of groups by where they come from, and the
//! roots as a keyboard, the sharps' row over the flats'.

use llamatron_core::editing::picker::{PickerGroup, PickerPage};
use llamatron_music_theory::constants::scales;
use llamatron_strings::labels;

use crate::file::constants::file_format;
use crate::values::tables::note::{FLAT_NAMES, SHARP_NAMES};

/// A column of a page of kinds: its groups, each a heading and the kinds under it by their file words.
type KindColumn = &'static [(&'static str, &'static [&'static str])];
const KIND_PAGES: &[(&str, &[KindColumn])] = &[
    (
        labels::MSG_SCALE_PAGE_COMMON,
        &[
            &[(
                labels::MSG_SCALE_GROUP_MODES,
                &[
                    file_format::ChordQualityWords::MAJOR,
                    scales::ScaleTypeWords::IONIAN,
                    scales::ScaleTypeWords::DORIAN,
                    scales::ScaleTypeWords::PHRYGIAN,
                    scales::ScaleTypeWords::LYDIAN,
                    scales::ScaleTypeWords::MIXOLYDIAN,
                    file_format::NamedProgressionWords::MINOR,
                    scales::ScaleTypeWords::AEOLIAN,
                    scales::ScaleTypeWords::NATURAL_MINOR,
                    scales::ScaleTypeWords::LOCRIAN,
                ],
            )],
            &[
                (
                    labels::MSG_SCALE_GROUP_MINOR_AND_MAJOR,
                    &[
                        scales::ScaleTypeWords::HARMONIC_MINOR,
                        scales::ScaleTypeWords::MELODIC_MINOR,
                        scales::ScaleTypeWords::HARMONIC_MAJOR,
                    ],
                ),
                (
                    labels::MSG_SCALE_GROUP_SYMMETRIC,
                    &[
                        scales::ScaleTypeWords::CHROMATIC,
                        scales::ScaleTypeWords::WHOLE_TONE,
                        scales::ScaleTypeWords::WHOLE_HALF_DIMINISHED,
                        scales::ScaleTypeWords::HALF_WHOLE_DIMINISHED,
                        file_format::ChordQualityWords::AUGMENTED,
                    ],
                ),
            ],
            &[(
                labels::MSG_SCALE_GROUP_PENTATONIC_AND_BLUES,
                &[
                    scales::ScaleTypeWords::MAJOR_PENTATONIC,
                    scales::ScaleTypeWords::MINOR_PENTATONIC,
                    scales::ScaleTypeWords::BLUES,
                    scales::ScaleTypeWords::MAJOR_BLUES,
                    scales::ScaleTypeWords::EGYPTIAN,
                ],
            )],
        ],
    ),
    (
        labels::MSG_SCALE_PAGE_JAZZ_AND_WORLD,
        &[
            &[
                (
                    labels::MSG_SCALE_GROUP_MELODIC_MINOR,
                    &[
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
                    labels::MSG_SCALE_GROUP_JAZZ,
                    &[
                        scales::ScaleTypeWords::BEBOP_DOMINANT,
                        scales::ScaleTypeWords::BEBOP_MAJOR,
                        scales::ScaleTypeWords::PROMETHEUS,
                    ],
                ),
            ],
            &[(
                labels::MSG_SCALE_GROUP_MIDDLE_EAST_AND_EUROPE,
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
            )],
            &[
                (
                    labels::MSG_SCALE_GROUP_EAST_ASIA,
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
                    labels::MSG_SCALE_GROUP_INDIA,
                    &[
                        scales::ScaleTypeWords::TODI,
                        scales::ScaleTypeWords::MARWA,
                        scales::ScaleTypeWords::PURVI,
                    ],
                ),
            ],
        ],
    ),
];

/// The kinds of scale on their pages, each page's columns of groups under their headings.
pub(crate) fn kind_pages() -> Vec<PickerPage> {
    let group = |(heading, kinds): &(&'static str, &[&str])| PickerGroup {
        heading: Some(heading),
        keys: kinds.iter().map(|kind| kind.to_string()).collect(),
    };
    let page = |(label, columns): &(&'static str, &[KindColumn])| PickerPage {
        label: Some(label),
        columns: columns.iter().map(|groups| groups.iter().map(group).collect()).collect(),
    };
    KIND_PAGES.iter().map(page).collect()
}

/// The roots as a keyboard: a column for each note, its sharp's name over its flat's where the two differ.
pub(crate) fn root_keyboard() -> Vec<PickerPage> {
    let column = |(sharp, flat): (&&str, &&str)| {
        let mut keys = vec![sharp.to_string()];
        if flat != sharp {
            keys.push(flat.to_string());
        }
        vec![PickerGroup { heading: None, keys }]
    };
    vec![PickerPage {
        label: None,
        columns: SHARP_NAMES.iter().zip(FLAT_NAMES).map(column).collect(),
    }]
}
