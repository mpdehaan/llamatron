// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Pickers for a scale's root and kind.

use llamatron_model::file::constants::file_format;
use llamatron_model::values::scale::ScaleType;
use llamatron_model::values::tables::note::{FLAT_NAMES, ROOT_NAMES, SHARP_NAMES};
use llamatron_music_theory::constants::scales;
use llamatron_strings::messages;

use crate::dialogs::grouped_grid;
use crate::fields::question::Question;
use crate::music::scales::scale_notes;
use crate::prelude::*;
use crate::widgets::panels::grid_picker::{GridCell, GridPage};

pub(crate) fn root_and_kind(app: &App, scale: &str) -> (String, String) {
    match app.document.setlist().named_scale(scale) {
        Some(found) => (
            found.root().as_str().unwrap_or("").to_string(),
            found.kind().as_str().unwrap_or("").to_string(),
        ),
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
                    file_format::Quality::MAJOR,
                    scales::ScaleKind::IONIAN,
                    scales::ScaleKind::DORIAN,
                    scales::ScaleKind::PHRYGIAN,
                    scales::ScaleKind::LYDIAN,
                    scales::ScaleKind::MIXOLYDIAN,
                    file_format::NamedProgression::MINOR,
                    scales::ScaleKind::AEOLIAN,
                    scales::ScaleKind::NATURAL_MINOR,
                    scales::ScaleKind::LOCRIAN,
                ],
            )],
            &[
                (
                    labels::MSG_SCALE_GROUP_MINOR_AND_MAJOR,
                    &[
                        scales::ScaleKind::HARMONIC_MINOR,
                        scales::ScaleKind::MELODIC_MINOR,
                        scales::ScaleKind::HARMONIC_MAJOR,
                    ],
                ),
                (
                    labels::MSG_SCALE_GROUP_SYMMETRIC,
                    &[
                        scales::ScaleKind::CHROMATIC,
                        scales::ScaleKind::WHOLE_TONE,
                        scales::ScaleKind::WHOLE_HALF_DIMINISHED,
                        scales::ScaleKind::HALF_WHOLE_DIMINISHED,
                        file_format::Quality::AUGMENTED,
                    ],
                ),
            ],
            &[(
                labels::MSG_SCALE_GROUP_PENTATONIC_AND_BLUES,
                &[
                    scales::ScaleKind::MAJOR_PENTATONIC,
                    scales::ScaleKind::MINOR_PENTATONIC,
                    scales::ScaleKind::BLUES,
                    scales::ScaleKind::MAJOR_BLUES,
                    scales::ScaleKind::EGYPTIAN,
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
                    labels::MSG_SCALE_GROUP_JAZZ,
                    &[
                        scales::ScaleKind::BEBOP_DOMINANT,
                        scales::ScaleKind::BEBOP_MAJOR,
                        scales::ScaleKind::PROMETHEUS,
                    ],
                ),
            ],
            &[(
                labels::MSG_SCALE_GROUP_MIDDLE_EAST_AND_EUROPE,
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
            )],
            &[
                (
                    labels::MSG_SCALE_GROUP_EAST_ASIA,
                    &[
                        scales::ScaleKind::HIRAJOSHI,
                        scales::ScaleKind::IN_SEN,
                        scales::ScaleKind::IWATO,
                        scales::ScaleKind::KUMOI,
                        scales::ScaleKind::YO,
                        scales::ScaleKind::RYUKYU,
                    ],
                ),
                (
                    labels::MSG_SCALE_GROUP_INDIA,
                    &[scales::ScaleKind::TODI, scales::ScaleKind::MARWA, scales::ScaleKind::PURVI],
                ),
            ],
        ],
    ),
];

fn root_index(name: &str) -> Option<usize> {
    ROOT_NAMES.iter().position(|root| *root == name)
}

fn root_keyboard() -> Vec<Vec<GridCell>> {
    let mut sharps = Vec::new();
    let mut flats = Vec::new();
    for (sharp, flat) in SHARP_NAMES.iter().zip(FLAT_NAMES) {
        sharps.push(root_index(sharp).map_or(GridCell::Gap, GridCell::Choice));
        let flat_index = if flat == sharp { None } else { root_index(flat) };
        flats.push(flat_index.map_or(GridCell::Gap, GridCell::Choice));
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
        pages: vec![GridPage::unnamed(grid)],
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
        pages.push(GridPage::named(page, grouped_grid(&indexed_columns)));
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
