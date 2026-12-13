// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Pickers for a scale's root and kind.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format;
use llamatron_model::objects::named::{KIND, ROOT};
use llamatron_model::values::scale::ScaleType;
use llamatron_model::values::tables::note::{FLAT_NAMES, ROOT_NAMES, SHARP_NAMES};
use llamatron_music_theory::constants::scales;
use llamatron_session::music::scales::scale_notes;
use llamatron_strings::messages;

use crate::dialogs::grouped_grid;
use crate::fields::question::Question;
use crate::prelude::*;
use crate::widgets::panels::grid_picker::{GridPickerCell, GridPickerPage};

pub(crate) fn root_and_kind(app: &App, scale: &str) -> (String, String) {
    match app.session.document.setlist().named_scale(scale) {
        Some(found) => (found.get(&ROOT), found.get(&KIND)),
        None => (String::new(), String::new()),
    }
}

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

fn root_index(name: &str) -> Option<usize> {
    ROOT_NAMES.iter().position(|root| *root == name)
}

fn root_keyboard() -> Vec<Vec<GridPickerCell>> {
    let mut sharps = Vec::new();
    let mut flats = Vec::new();
    for (sharp, flat) in SHARP_NAMES.iter().zip(FLAT_NAMES) {
        sharps.push(root_index(sharp).map_or(GridPickerCell::Gap, GridPickerCell::Choice));
        let flat_index = if flat == sharp { None } else { root_index(flat) };
        flats.push(flat_index.map_or(GridPickerCell::Gap, GridPickerCell::Choice));
    }
    vec![sharps, flats]
}

pub(crate) fn root_picker(root: &str) -> Question {
    let names: Vec<String> = ROOT_NAMES.iter().map(|name| name.to_string()).collect();
    let grid = root_keyboard();
    Question::Grid {
        title: messages::MSG_ROOT_TITLE.to_string(),
        options: names.clone(),
        current: root_index(root).unwrap_or(0),
        choices: names,
        pages: vec![GridPickerPage::unnamed(grid)],
        details: None,
    }
}

fn kind_index(kinds: &[String], name: &str) -> usize {
    let found = kinds.iter().position(|kind_name| kind_name == name);
    found.unwrap_or(0)
}

fn column_indexes(groups: KindColumn, kinds: &[String]) -> Vec<(String, Vec<usize>)> {
    let mut column = Vec::new();
    for (heading, names) in groups {
        let mut indexes = Vec::new();
        for name in *names {
            indexes.push(kind_index(kinds, name));
        }
        column.push((heading.to_string(), indexes));
    }
    column
}

fn notes_detail(root: &str, kind: &str) -> String {
    let label = ScaleType::shown_name_of(kind);
    let notes = scale_notes(root, kind);
    let words = [
        (fill::ROOT, root.into()),
        (fill::KIND, label.as_str().into()),
        (fill::NOTES, notes.as_str().into()),
    ];
    named(messages::MSG_SCALE_NOTES_DETAIL, &words)
}

pub(crate) fn kind_picker(root: &str, kind: &str) -> Question {
    let kinds = ScaleType::file_names();
    let mut shown = Vec::new();
    let mut details = Vec::new();
    for kind_name in &kinds {
        shown.push(ScaleType::shown_name_of(kind_name));
        details.push(notes_detail(root, kind_name));
    }
    let mut pages = Vec::new();
    for (page, columns) in KIND_PAGES {
        let mut indexed_columns = Vec::new();
        for groups in *columns {
            indexed_columns.push(column_indexes(groups, &kinds));
        }
        pages.push(GridPickerPage::named(page, grouped_grid(&indexed_columns)));
    }
    Question::Grid {
        title: named(messages::MSG_KIND_TITLE, &[(fill::ROOT, root.into())]),
        options: shown,
        current: kind_index(&kinds, kind),
        choices: kinds,
        pages,
        details: Some(details),
    }
}
